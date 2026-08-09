//! CPU-feature dispatch and the raw SIMD loads shared by the scanners.

#![allow(
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    clippy::cast_possible_truncation,
    clippy::cast_lossless,
    clippy::cast_ptr_alignment,
    clippy::ptr_as_ptr,
    reason = "SIMD intrinsics require byte<->signed and aligned-pointer casts; all uses are reviewed and property-tested against a scalar oracle"
)]

/// Borrow exactly `N` bytes starting at `at`, or `None` if they are not in
/// bounds.
///
/// This is how the SIMD loops turn an index into something a load will accept.
/// The callers' loop guards already ensure the range is in bounds, so the
/// `None` arm is unreachable in practice; the point is that being wrong yields a
/// missed chunk instead of undefined behaviour.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
#[inline]
pub(super) fn chunk<const N: usize>(hay: &[u8], at: usize) -> Option<&[u8; N]> {
    hay.get(at..)?.first_chunk::<N>()
}

/// Load 16 bytes into an SSE2 register.
///
/// SSE2 is part of the `x86_64` baseline, so no target-feature gate is required.
///
/// Deliberately `#[inline]` and not `#[inline(always)]`: forcing it inline
/// measurably bloated the shared benchmark binary and cost ~20% on an unrelated
/// `memmem` literal scan through code-layout pressure alone.
#[cfg(target_arch = "x86_64")]
#[inline]
pub(super) fn load128(bytes: &[u8; 16]) -> core::arch::x86_64::__m128i {
    use core::arch::x86_64::*;
    // SAFETY: `bytes` is exactly 16 readable bytes by its type, which is what
    // `_mm_loadu_si128` reads. The load is unaligned, so alignment is unconstrained.
    unsafe { _mm_loadu_si128(bytes.as_ptr().cast::<__m128i>()) }
}

/// Load 32 bytes into an AVX2 register.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
pub(super) fn load256(bytes: &[u8; 32]) -> core::arch::x86_64::__m256i {
    use core::arch::x86_64::*;
    // SAFETY: `bytes` is exactly 32 readable bytes by its type, which is what
    // `_mm256_loadu_si256` reads. The load is unaligned, so alignment is unconstrained.
    unsafe { _mm256_loadu_si256(bytes.as_ptr().cast::<__m256i>()) }
}

/// Load 16 bytes into a NEON register.
///
/// NEON is part of the `AArch64` baseline, so no target-feature gate is required.
#[cfg(target_arch = "aarch64")]
#[inline]
pub(super) fn load_neon(bytes: &[u8; 16]) -> core::arch::aarch64::uint8x16_t {
    use core::arch::aarch64::*;
    // SAFETY: `bytes` is exactly 16 readable bytes by its type, which is what
    // `vld1q_u8` reads.
    unsafe { vld1q_u8(bytes.as_ptr()) }
}

/// NEON has no `movemask`; instead we pack the per-lane comparison result (each
/// lane `0x00` or `0xFF`) into a `u64` giving every input lane a 4-bit *nibble*
/// (`0xF` when it matched). The lowest matching lane is then `trailing_zeros() >> 2`
/// and its nibble is cleared with `mask &= !(0xF << (lane * 4))`. This is the
/// standard `shrn`-by-4 reduction used by portable NEON scanners.
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
pub(super) fn neon_mask_nibbles(cmp: core::arch::aarch64::uint8x16_t) -> u64 {
    use core::arch::aarch64::*;
    // Pure register operations, so no memory access and hence no `unsafe`.
    let narrowed = vshrn_n_u16(vreinterpretq_u16_u8(cmp), 4);
    vget_lane_u64(vreinterpret_u64_u8(narrowed), 0)
}

/// Which implementation a [`RangeScanner`] dispatches to. Chosen once at
/// construction via runtime CPU feature detection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Backend {
    /// Portable fallback; the only backend on targets without a SIMD path.
    #[cfg_attr(
        all(
            not(test),
            not(regexity_backend = "scalar"),
            any(target_arch = "x86_64", target_arch = "aarch64")
        ),
        expect(
            dead_code,
            reason = "Scalar backend is unused when a SIMD backend is available but is the only backend on other arches; tests drive it explicitly as the oracle"
        )
    )]
    Scalar,
    #[cfg(target_arch = "x86_64")]
    Sse2,
    #[cfg(target_arch = "x86_64")]
    Avx2,
    /// 128-bit NEON; the baseline (always-available) backend on `AArch64`.
    #[cfg(target_arch = "aarch64")]
    Neon,
}

/// The backend a build forces, or `None` when it forces nothing.
///
/// Set by `--cfg regexity_backend --cfg regexity_backend="<name>"`, which is how
/// the instruction-count driver measures the arms this host would not select:
/// every published number comes from whichever backend the benchmark machine
/// detects, so the others are executed only by the correctness tests, which
/// measure nothing. A `cfg` rather than a Cargo feature because it must reach an
/// ordinary dependency build unchanged -- nothing in a released build can set
/// it, and no public API grows to accommodate it.
///
/// Both spellings are needed and they are not redundant: `cfg(name)` is false
/// for a `--cfg name="value"`, so the bare flag is what the presence checks
/// test and the valued one is what selects between the constants below.
///
/// Naming a value this target has no backend for, or misspelling one, leaves the
/// constant undefined and fails the build. That is the intent: a forced arm that
/// silently fell back to the detected one would produce a plausible number for
/// the wrong backend, which is worse than no number.
///
/// There is deliberately no `"avx2"`. Calling a `#[target_feature(enable =
/// "avx2")]` function on a CPU without AVX2 is undefined behaviour, and a
/// build-time flag cannot know what it will run on; a host that has AVX2 already
/// reaches that arm as `"native"`, and one that does not cannot measure it at
/// all. So the forceable arms are exactly the ones every CPU of the target can
/// execute.
#[cfg(regexity_backend = "native")]
const FORCED: Option<Backend> = None;
#[cfg(regexity_backend = "scalar")]
const FORCED: Option<Backend> = Some(Backend::Scalar);
#[cfg(all(target_arch = "x86_64", regexity_backend = "sse2"))]
const FORCED: Option<Backend> = Some(Backend::Sse2);
#[cfg(all(target_arch = "aarch64", regexity_backend = "neon"))]
const FORCED: Option<Backend> = Some(Backend::Neon);

/// The name of the backend this build actually dispatches to.
///
/// The forcing flag says what was asked for; this says what happened, and the
/// driver refuses to record a number until the two agree. Without it a flag that
/// stopped reaching the library -- the ordinary failure of a `cfg` carried
/// through `RUSTFLAGS` -- would leave every arm measuring the detected backend
/// under three different baseline names.
#[cfg(regexity_backend)]
pub fn selected_backend_name() -> &'static str {
    match select_backend() {
        Backend::Scalar => "scalar",
        #[cfg(target_arch = "x86_64")]
        Backend::Sse2 => "sse2",
        #[cfg(target_arch = "x86_64")]
        Backend::Avx2 => "avx2",
        #[cfg(target_arch = "aarch64")]
        Backend::Neon => "neon",
    }
}

/// Choose the fastest available backend for this CPU, once. With `std`, AVX2 is
/// selected by runtime feature detection; without it, by the compile-time target
/// features (so a `no_std` build must be compiled with `+avx2` to use AVX2).
pub(super) fn select_backend() -> Backend {
    #[cfg(regexity_backend)]
    if let Some(forced) = FORCED {
        return forced;
    }
    detect_backend()
}

/// What this CPU supports, ignoring any forcing flag.
fn detect_backend() -> Backend {
    #[cfg(target_arch = "x86_64")]
    {
        #[cfg(feature = "std")]
        let has_avx2 = std::is_x86_feature_detected!("avx2");
        #[cfg(not(feature = "std"))]
        let has_avx2 = cfg!(target_feature = "avx2");
        x86_backend(has_avx2)
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        Backend::Scalar
    }
    #[cfg(target_arch = "aarch64")]
    {
        // NEON is guaranteed by the AArch64 baseline, so no runtime detection is
        // needed (mirroring how SSE2 is guaranteed on x86_64).
        Backend::Neon
    }
}

/// The `x86_64` backend implied by AVX2 availability. Split out from
/// [`select_backend`] so both outcomes are reachable on a host that has AVX2.
#[cfg(target_arch = "x86_64")]
const fn x86_backend(has_avx2: bool) -> Backend {
    if has_avx2 {
        Backend::Avx2
    } else {
        // SSE2 is guaranteed by the x86_64 baseline.
        Backend::Sse2
    }
}

/// Every backend this CPU can actually *execute*, so scanner tests can drive
/// each dispatch arm rather than only the one this CPU happens to select.
///
/// This is a function rather than a `const` slice because AVX2 must be filtered
/// by the same runtime detection [`select_backend`] uses. Calling a
/// `#[target_feature(enable = "avx2")]` function on a CPU without AVX2 is
/// undefined behaviour, and the tests reach the AVX2 arm by assigning
/// `Backend::Avx2` into a scanner's private field, which bypasses
/// `select_backend` entirely. A `const` list gated only on
/// `cfg(target_arch = "x86_64")` therefore promised something the CPU might not
/// be able to keep.
///
/// In this repository `.cargo/config.toml` sets `-C target-cpu=x86-64-v3`, so
/// AVX2 has in practice always been present — but that flag exists to keep
/// benchmarks fair, not to uphold a safety invariant, and nothing failed
/// loudly if it were removed or overridden through `RUSTFLAGS`.
#[cfg(test)]
pub(super) fn test_backends() -> alloc::vec::Vec<Backend> {
    #[cfg(target_arch = "x86_64")]
    let backends = test_backends_for(matches!(select_backend(), Backend::Avx2));
    #[cfg(not(target_arch = "x86_64"))]
    let backends = test_backends_for(false);
    backends
}

/// The backend list implied by AVX2 availability. Split out from
/// [`test_backends`] for the same reason [`x86_backend`] is split out of
/// [`select_backend`]: it makes the has-AVX2 and no-AVX2 outcomes both testable
/// on a single host. Without the split, the guard that keeps AVX2 out of the
/// list can only be exercised on a machine that lacks AVX2 — which is precisely
/// the machine nobody runs the tests on.
#[cfg(test)]
fn test_backends_for(has_avx2: bool) -> alloc::vec::Vec<Backend> {
    let mut backends = alloc::vec![Backend::Scalar];
    #[cfg(target_arch = "x86_64")]
    {
        // SSE2 is guaranteed by the x86_64 baseline.
        backends.push(Backend::Sse2);
        if has_avx2 {
            backends.push(Backend::Avx2);
        }
    }
    #[cfg(target_arch = "aarch64")]
    {
        let _ = has_avx2;
        backends.push(Backend::Neon);
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    let _ = has_avx2;
    backends
}

#[cfg(test)]
mod tests {
    use super::{Backend, select_backend, test_backends};
    #[cfg(target_arch = "x86_64")]
    use super::{test_backends_for, x86_backend};

    #[cfg(target_arch = "x86_64")]
    #[test]
    fn x86_backend_prefers_avx2_and_falls_back_to_sse2() {
        assert_eq!(x86_backend(true), Backend::Avx2);
        assert_eq!(x86_backend(false), Backend::Sse2);
        // Whichever this CPU has, it is one of the two.
        assert!(matches!(select_backend(), Backend::Avx2 | Backend::Sse2));
    }

    /// The soundness invariant behind every `unsafe` dispatch arm in this
    /// module: a backend is offered to the tests only if this CPU can execute
    /// it. Calling a `#[target_feature(enable = "avx2")]` function without AVX2
    /// is undefined behaviour, and the scanner tests reach that arm by writing
    /// `Backend::Avx2` straight into a private field.
    #[test]
    fn test_backends_lists_only_executable_backends() {
        let backends = test_backends();
        assert!(backends.contains(&Backend::Scalar));
        #[cfg(target_arch = "x86_64")]
        {
            // SSE2 is part of the x86_64 baseline, so it is always executable.
            assert!(backends.contains(&Backend::Sse2));
            // AVX2 appears if and only if detection confirmed it. Asserting the
            // biconditional catches unsoundness (offered but unavailable) and
            // silently lost coverage (available but never exercised) alike.
            assert_eq!(
                backends.contains(&Backend::Avx2),
                matches!(select_backend(), Backend::Avx2),
                "AVX2 must be offered exactly when the CPU supports it"
            );

            // Both outcomes, on any host: the check above can only observe
            // whichever one this CPU happens to be.
            assert!(!test_backends_for(false).contains(&Backend::Avx2));
            assert!(test_backends_for(true).contains(&Backend::Avx2));
        }
        #[cfg(target_arch = "aarch64")]
        assert!(backends.contains(&Backend::Neon));
    }

    /// NEON is selected, not merely listed.
    ///
    /// The CI job that exists to run the NEON arms names this test. Without it
    /// that job proves nothing: `select_backend` returning `Scalar` on an
    /// aarch64 runner would leave every scanner assertion green while
    /// `find_neon` -- the arm carrying the `unsafe` -- stayed unexecuted, which
    /// is exactly the state the job was added to end.
    ///
    /// aarch64-only because it is a statement about that target's baseline;
    /// the CI step therefore also checks that the test *ran*, since a filter
    /// matching nothing is a silent pass.
    #[cfg(target_arch = "aarch64")]
    #[test]
    fn neon_is_the_selected_backend() {
        assert_eq!(select_backend(), Backend::Neon);
        assert!(test_backends().contains(&Backend::Neon));
    }
}
