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
            inner: Box::new(Builtin::CharRanges(ranges.to_vec())),
            ascii,
            negated,
        };
    }

    let mut out = ranges.to_vec();
    for (lo, hi) in ranges {
        for cp in (*lo as u32)..=(*hi as u32) {
            if let Some(ch) = char::from_u32(cp) {
                let variants = if ascii {
                    ascii_case_variants(ch)
                } else {
                    case_variants(ch)
                };
                for v in variants {
                    if v != ch {
                        out.push((v, v));
                    }
                }
            }
        }
    }
    let out = normalize_ranges(out);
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
