#[cfg(target_arch = "x86_64")]
use super::backend::{Backend, load256, select_backend};

/// Find an ASCII-folded pair, also accepting any high second byte when `HIGH`.
#[doc(hidden)]
#[inline]
#[must_use]
pub fn find_folded_ascii_pair<const FIRST: u8, const SECOND: u8, const HIGH: bool>(
    bytes: &[u8],
    from: usize,
) -> Option<usize> {
    const { assert!(FIRST.is_ascii() && SECOND.is_ascii()) };
    let remaining = bytes.get(from..)?;
    #[cfg(target_arch = "x86_64")]
    if remaining.len() >= 33 && select_backend() == Backend::Avx2 {
        // SAFETY: the selected backend checks AVX2 support.
        return unsafe { find_avx2::<FIRST, SECOND, HIGH>(bytes, from) };
    }
    let _ = remaining;
    find_scalar::<FIRST, SECOND, HIGH>(bytes, from)
}

fn find_scalar<const FIRST: u8, const SECOND: u8, const HIGH: bool>(
    bytes: &[u8],
    from: usize,
) -> Option<usize> {
    bytes
        .get(from..)?
        .windows(2)
        .position(|pair| {
            pair[0].eq_ignore_ascii_case(&FIRST)
                && (pair[1].eq_ignore_ascii_case(&SECOND) || (HIGH && !pair[1].is_ascii()))
        })
        .map(|at| from + at)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
fn find_avx2<const FIRST: u8, const SECOND: u8, const HIGH: bool>(
    bytes: &[u8],
    from: usize,
) -> Option<usize> {
    use core::arch::x86_64::*;
    const LANES: usize = 32;
    let first_case = _mm256_set1_epi8(if FIRST.is_ascii_alphabetic() { 32 } else { 0 });
    let second_case = _mm256_set1_epi8(if SECOND.is_ascii_alphabetic() { 32 } else { 0 });
    let first_value = _mm256_set1_epi8(i8::from_ne_bytes([FIRST.to_ascii_lowercase()]));
    let second_value = _mm256_set1_epi8(i8::from_ne_bytes([SECOND.to_ascii_lowercase()]));
    let pair = |left: &[u8; LANES], right: &[u8; LANES]| {
        let left = _mm256_cmpeq_epi8(_mm256_or_si256(load256(left), first_case), first_value);
        let right = load256(right);
        let matched = _mm256_cmpeq_epi8(_mm256_or_si256(right, second_case), second_value);
        // Only the sign bit survives movemask, so a high input byte also accepts.
        let right = if HIGH {
            _mm256_or_si256(matched, right)
        } else {
            matched
        };
        _mm256_and_si256(left, right)
    };
    let first = &bytes[..bytes.len() - 1];
    let second = &bytes[1..];
    let mut base = from;
    for (left, right) in first[from..]
        .chunks_exact(4 * LANES)
        .zip(second[from..].chunks_exact(4 * LANES))
    {
        let (left, _) = left.as_chunks::<LANES>();
        let (right, _) = right.as_chunks::<LANES>();
        let masks = [
            pair(&left[0], &right[0]),
            pair(&left[1], &right[1]),
            pair(&left[2], &right[2]),
            pair(&left[3], &right[3]),
        ];
        let any = _mm256_or_si256(
            _mm256_or_si256(masks[0], masks[1]),
            _mm256_or_si256(masks[2], masks[3]),
        );
        if _mm256_movemask_epi8(any) != 0 {
            for (lane, vector) in masks.into_iter().enumerate() {
                let mask = u32::from_ne_bytes(_mm256_movemask_epi8(vector).to_ne_bytes());
                if mask != 0 {
                    return Some(base + lane * LANES + mask.trailing_zeros() as usize);
                }
            }
        }
        base += 4 * LANES;
    }
    let starts = first.len();
    if base == starts {
        return None;
    }
    let last = starts - LANES;
    let mut skip = base - base.min(last);
    base = base.min(last);
    loop {
        let left = first[base..base + LANES].try_into().ok()?;
        let right = second[base..base + LANES].try_into().ok()?;
        let vector = pair(left, right);
        let mask = u32::from_ne_bytes(_mm256_movemask_epi8(vector).to_ne_bytes()) >> skip << skip;
        skip = 0;
        if mask != 0 {
            return Some(base + mask.trailing_zeros() as usize);
        }
        if base == last {
            return None;
        }
        base = (base + LANES).min(last);
    }
}
