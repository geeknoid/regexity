//! Case folding: the variants of a character, and the built-in a folded range
//! set collapses back to.

use core::array;
use core::iter::{Chain, Copied, Take};
use core::slice;

use super::Builtin;

type CaseVariants = Chain<Copied<slice::Iter<'static, char>>, Take<array::IntoIter<char, 3>>>;

fn variants(orbit: &'static [char], inline: [char; 3], len: usize) -> CaseVariants {
    orbit.iter().copied().chain(inline.into_iter().take(len))
}

/// The case-insensitive form of a built-in, or `None` when the built-in is
/// already closed under case mapping and needs no change.
pub(super) fn fold_builtin(b: &Builtin, ascii: bool) -> Option<Builtin> {
    match b {
        // A case variant of a digit / word / whitespace character is still a
        // digit / word / whitespace character, so these are already closed. Their
        // negations are too, since closure and complement commute for a closed set.
        Builtin::Digit
        | Builtin::NotDigit
        | Builtin::Word
        | Builtin::NotWord
        | Builtin::Space
        | Builtin::NotSpace
        | Builtin::AsciiDigit
        | Builtin::AsciiNotDigit
        | Builtin::AsciiWord
        | Builtin::AsciiNotWord
        | Builtin::AsciiSpace
        | Builtin::AsciiNotSpace
        | Builtin::PythonWord
        | Builtin::PythonNotWord
        | Builtin::PythonSpace
        | Builtin::PythonNotSpace
        | Builtin::DotNetWord
        | Builtin::DotNetNotWord => None,
        // Folding is idempotent.
        Builtin::CaseFolded { .. } => None,
        Builtin::CharRanges(r) => Some(folded_ranges(r, ascii, false)),
        Builtin::NotCharRanges(r) => Some(folded_ranges(r, ascii, true)),
        Builtin::UnicodeCategory(_) => Some(Builtin::CaseFolded {
            inner: Box::new(b.clone()),
            ascii,
            negated: false,
        }),
        // Fold the *positive* category and negate afterwards; see `CaseFolded`.
        Builtin::NotUnicodeCategory(name) => Some(Builtin::CaseFolded {
            inner: Box::new(Builtin::UnicodeCategory(name.clone())),
            ascii,
            negated: true,
        }),
        Builtin::CategoryMask(_) => Some(Builtin::CaseFolded {
            inner: Box::new(b.clone()),
            ascii,
            negated: false,
        }),
        Builtin::NotCategoryMask(mask) => Some(Builtin::CaseFolded {
            inner: Box::new(Builtin::CategoryMask(*mask)),
            ascii,
            negated: true,
        }),
    }
}

static FOLD_RUNS: &[(char, char, i32)] = include!("fold_runs.rs");

/// Append the case-folding partners of `lo..=hi` to `out`.
///
/// The caller is assumed to retain `lo..=hi` itself; interior partners inside an
/// alternating adjacent-pair block are already covered by `lo..=hi`, so only the
/// boundary endpoints can contribute new characters there.
pub(crate) fn push_folded_variants(lo: char, hi: char, ascii: bool, out: &mut Vec<(char, char)>) {
    if ascii {
        let upper_lo = lo.max('A');
        let upper_hi = hi.min('Z');
        if upper_lo <= upper_hi {
            let mapped_lo = char::from_u32(upper_lo as u32 + 32).expect("ASCII letter + 32");
            let mapped_hi = char::from_u32(upper_hi as u32 + 32).expect("ASCII letter + 32");
            if mapped_lo < lo || mapped_hi > hi {
                out.push((mapped_lo, mapped_hi));
            }
        }
        let lower_lo = lo.max('a');
        let lower_hi = hi.min('z');
        if lower_lo <= lower_hi {
            let mapped_lo = char::from_u32(lower_lo as u32 - 32).expect("ASCII letter - 32");
            let mapped_hi = char::from_u32(lower_hi as u32 - 32).expect("ASCII letter - 32");
            if mapped_lo < lo || mapped_hi > hi {
                out.push((mapped_lo, mapped_hi));
            }
        }
        return;
    }

    let start = FOLD_RUNS.partition_point(|&(_, run_hi, _)| run_hi < lo);
    for &(run_lo, run_hi, delta) in &FOLD_RUNS[start..] {
        if run_lo > hi {
            break;
        }
        let a = lo.max(run_lo);
        let b = hi.min(run_hi);
        if delta == 0 {
            if (a as u32 - run_lo as u32) & 1 == 1 {
                let partner = char::from_u32(a as u32 - 1).expect("valid fold partner");
                if partner < lo || partner > hi {
                    out.push((partner, partner));
                }
            }
            if (b as u32 - run_lo as u32) & 1 == 0 {
                let partner = char::from_u32(b as u32 + 1).expect("valid fold partner");
                if partner < lo || partner > hi {
                    out.push((partner, partner));
                }
            }
        } else {
            let mapped_lo =
                char::from_u32((a as u32).wrapping_add_signed(delta)).expect("valid fold partner");
            let mapped_hi =
                char::from_u32((b as u32).wrapping_add_signed(delta)).expect("valid fold partner");
            if mapped_lo < lo || mapped_hi > hi {
                out.push((mapped_lo, mapped_hi));
            }
        }
    }
}

/// Extend `ranges` in place with the case-folding partners of every range
/// originally present in `ranges`.
pub(crate) fn extend_folded_ranges(ranges: &mut Vec<(char, char)>, ascii: bool) {
    let original_len = ranges.len();
    for index in 0..original_len {
        let (lo, hi) = ranges[index];
        push_folded_variants(lo, hi, ascii, ranges);
    }
}

/// Case-fold an explicit range set. Small sets (every POSIX class, and any baked
/// property set of reasonable size) are expanded to literal ranges so the folding
/// costs nothing at match time; larger sets fall back to a runtime closure test.
pub(super) fn folded_ranges(ranges: &[(char, char)], ascii: bool, negated: bool) -> Builtin {
    let total: u32 = ranges
        .iter()
        .map(|(lo, hi)| *hi as u32 - *lo as u32 + 1)
        .fold(0u32, u32::saturating_add);

    if total > 0x1000 {
        return Builtin::CaseFolded {
            inner: Box::new(Builtin::CharRanges(std::rc::Rc::from(ranges))),
            ascii,
            negated,
        };
    }

    let mut out = ranges.to_vec();
    extend_folded_ranges(&mut out, ascii);
    let out = std::rc::Rc::from(normalize_ranges(out));
    if negated {
        Builtin::NotCharRanges(out)
    } else {
        Builtin::CharRanges(out)
    }
}

/// Sort and coalesce overlapping / adjacent ranges, so emitted `match` arms carry
/// no duplicate (and therefore unreachable) patterns.
pub(super) fn normalize_ranges(mut v: Vec<(char, char)>) -> Vec<(char, char)> {
    v.sort_unstable();
    let mut out: Vec<(char, char)> = Vec::with_capacity(v.len());
    for (lo, hi) in v {
        if let Some(last) = out.last_mut()
            && lo as u32 <= last.1 as u32 + 1
        {
            if hi > last.1 {
                last.1 = hi;
            }
            continue;
        }
        out.push((lo, hi));
    }
    out
}

/// The Unicode simple-case-folding equivalence class of a character.
///
/// Most characters are handled by case *mapping* (the character plus its
/// single-character upper/lower mappings), which for them agrees with case
/// folding. The 59 orbits where it does not are replaced wholesale from the
/// shared table; see `case_fold` for why mapping is wrong in both directions.
pub(crate) fn case_variants(c: char) -> CaseVariants {
    if let Some(orbit) = crate::case_fold::exceptional_fold_orbit(c) {
        return variants(orbit, ['\0'; 3], 0);
    }
    let mut inline = [c; 3];
    let mut len = 1;
    let mut upper = c.to_uppercase();
    if let Some(up) = upper.next()
        && upper.next().is_none()
        && up != c
    {
        inline[len] = up;
        len += 1;
    }
    let mut lower = c.to_lowercase();
    if let Some(lo) = lower.next()
        && lower.next().is_none()
        && lo != c
    {
        inline[len] = lo;
        len += 1;
    }
    variants(&[], inline, len)
}

/// ASCII-only case variants: an ASCII letter plus its other-case form; any other
/// character maps to just itself.
pub(crate) fn ascii_case_variants(c: char) -> CaseVariants {
    if c.is_ascii_alphabetic() {
        let other = if c.is_ascii_lowercase() {
            c.to_ascii_uppercase()
        } else {
            c.to_ascii_lowercase()
        };
        variants(&[], [c, other, c], 2)
    } else {
        variants(&[], [c; 3], 1)
    }
}
