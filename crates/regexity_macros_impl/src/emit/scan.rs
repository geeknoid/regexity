//! How a loop over a single unit finds its end, and the character-class
//! predicates that decision rests on.

use proc_macro2::TokenStream;
use quote::quote;

use crate::ast::SingleUnit;
use crate::char_class::{Builtin, CharClass, ClassItem};

use super::*;

/// How a vectorized loop finds its end.
#[cfg_attr(test, derive(Debug, PartialEq))]
pub(super) enum ScanKind {
    /// The unit matches every character: the loop runs to end of input.
    All,
    /// The unit matches everything except these ASCII "stop" bytes: scan to the
    /// first stop byte (`memchr`).
    Stops(Vec<u8>),
    /// Scan with a `RangeScanner` over these ASCII ranges. With `complement`, the
    /// loop end is the first byte **outside** the ranges (a positive ASCII-only
    /// class); otherwise it is the first byte **inside** them (a class that
    /// matches every non-ASCII character, so only an ASCII non-member can stop
    /// the run).
    Ranges {
        ranges: Vec<(u8, u8)>,
        complement: bool,
    },
}

// Table-based SIMD classification has no range-count-dependent cost.
// ASCII has at most 64 disjoint ranges. The calibrated density gate still
// rejects frequent candidates. SSE2-only RangeScanner handles its own
// compare-chain cutoff with the scalar bitmap.

/// Whether the compile-time ASCII membership of `cc` (`CharClass::contains` over
/// `0..0x80`) is *exact*, rather than the mere superset
/// [`class_ascii_membership_reliable`] asks for.
///
/// A loop scan needs exactness in **both** directions: under-reporting a member
/// ends the run early and truncates the match, while over-reporting runs past
/// the real end. A `\p{...}` built-in used to be excluded because its
/// compile-time answer only approximated the match-time one; it is now the same
/// answer, computed from the same shared table, so it is admitted. A
/// `CaseFolded` closure is not: its members come from the fold orbits at match
/// time, which is a different agreement from this one.
/// The runtime closure-folding helper for a `CaseFolded` class: the ASCII-only
/// variant when the pattern is not in Unicode mode, the full folder otherwise.
pub(super) fn case_folding_helper(rt: &TokenStream, ascii: bool) -> TokenStream {
    if ascii {
        quote! { #rt::ascii_case_folded_any }
    } else {
        quote! { #rt::case_folded_any }
    }
}

pub(crate) fn class_ascii_membership_exact(cc: &CharClass) -> bool {
    if cc
        .ops
        .iter()
        .any(|(_, rhs)| !class_ascii_membership_exact(rhs))
    {
        return false;
    }
    !cc.items
        .iter()
        .any(|it| matches!(it, ClassItem::Builtin(Builtin::CaseFolded { .. })))
}

/// Whether `item` matches every scalar value `>= 0x80`.
pub(super) fn item_matches_all_non_ascii(item: &ClassItem) -> bool {
    match item {
        ClassItem::Range(lo, hi) => (*lo as u32) <= 0x80 && *hi == '\u{10FFFF}',
        // Only the ASCII-mode built-ins are complements of an ASCII-only set. The
        // Unicode forms are not: `\W` does not match `é`, and `\D` does not match
        // an Arabic-Indic digit, so neither can be scanned as "every high byte
        // continues the run".
        ClassItem::Builtin(
            Builtin::AsciiNotDigit | Builtin::AsciiNotWord | Builtin::AsciiNotSpace,
        ) => true,
        ClassItem::Builtin(_) => false,
    }
}

/// Whether `item` matches only ASCII.
pub(super) fn item_matches_no_non_ascii(item: &ClassItem) -> bool {
    match item {
        ClassItem::Range(_, hi) => (*hi as u32) < 0x80,
        ClassItem::Builtin(Builtin::AsciiDigit | Builtin::AsciiWord | Builtin::AsciiSpace) => true,
        ClassItem::Builtin(Builtin::CharRanges(rs)) => rs.iter().all(|(_, hi)| (*hi as u32) < 0x80),
        ClassItem::Builtin(_) => false,
    }
}

/// Whether `cc` matches no character `>= 0x80`, so the first non-member **byte**
/// ends the run and is necessarily a `char` boundary.
///
/// Conservative: a `false` only forgoes a vectorization.
pub(super) fn class_matches_no_non_ascii(cc: &CharClass) -> bool {
    if cc.has_ops() {
        return false;
    }
    if cc.negated {
        // Negating something that covers all of the high range leaves none of it.
        cc.items.iter().any(item_matches_all_non_ascii)
    } else {
        cc.items.iter().all(item_matches_no_non_ascii)
    }
}

/// Whether `cc` matches every character `>= 0x80`, so no multi-byte character can
/// end the run and only an ASCII non-member can.
///
/// Conservative: a `false` only forgoes a vectorization.
pub(super) fn class_matches_all_non_ascii(cc: &CharClass) -> bool {
    if cc.has_ops() {
        return false;
    }
    if cc.negated {
        cc.items.iter().all(item_matches_no_non_ascii)
    } else {
        cc.items.iter().any(item_matches_all_non_ascii)
    }
}

/// Pick a `RangeScanner`-based loop end for a class the `memchr` arms could not
/// handle. Returns `None` unless the class is exactly ASCII-decidable *and* its
/// behaviour on high bytes is uniform.
pub(super) fn range_loop_scan(cc: &CharClass) -> Option<ScanKind> {
    if !class_ascii_membership_exact(cc) {
        return None;
    }
    let member = |b: u8| cc.contains(b as char);
    // The run continues while the unit matches. Which byte ends it depends
    // entirely on how the class treats the high range.
    let complement = if class_matches_no_non_ascii(cc) {
        // Every high byte ends the run, exactly like an ASCII non-member, so scan
        // for the first non-member.
        true
    } else if class_matches_all_non_ascii(cc) {
        // No high byte can end the run, so scan for the first ASCII non-member --
        // which is a plain membership scan over the complement ranges.
        false
    } else {
        // The class matches some high characters but not others (Unicode `\w`,
        // `\d`, `\s` and their negations all do), so only a decode can tell
        // whether a high byte ends the run.
        //
        // A two-stage scan -- vector-search for "ASCII stop or any high byte",
        // then decode and re-test each high candidate -- was implemented and
        // measured, and it is a **loss**: it cost +10% instructions on the
        // `words` benchmark (`\w+`), +4.5% on `before-holmes` and +2.7% on
        // `word-ending-n`. Runs of these classes are short in real text (an
        // English word is ~5 characters), and per-call scanner setup does not
        // amortize over so few bytes, whereas the scalar loop's `decode_char` has
        // an inlined ASCII fast path. Leave these to the scalar loop.
        return None;
    };
    let ranges = ascii_member_ranges(|b| if complement { member(b) } else { !member(b) });
    if ranges.is_empty() {
        return None;
    }
    Some(ScanKind::Ranges { ranges, complement })
}

/// The ASCII member ranges and high-byte policy of a class whose *runs* can be
/// scanned, for [`StartOpt::ClassRun`].
///
/// One `RangeScanner` over these ranges answers both halves of a run scan:
/// `find` is the first member, `find_complement` the first non-member. That
/// pairing is what makes a run scan linear in the haystack — the dense case
/// finishes `find` at once and does its work in `find_complement`, and the
/// sparse case does the reverse.
///
/// The requirements are exactly [`range_loop_scan`]'s, and for the same reason:
/// membership must be exact in both directions, since under-reporting ends a run
/// early and could skip a real match start. Over-reporting is merely a wasted
/// candidate, which is why a class that matches *every* high character is
/// admitted with `include_high` — a byte run is then at least as long as the
/// character run the pattern asked for, so the length test can only be
/// generous.
///
/// [`StartOpt::ClassRun`]: super::analysis::StartOpt::ClassRun
pub(super) fn class_run_ranges(cc: &CharClass) -> Option<(Vec<(u8, u8)>, bool)> {
    if !class_ascii_membership_exact(cc) {
        return None;
    }
    let include_high = if class_matches_no_non_ascii(cc) {
        false
    } else if class_matches_all_non_ascii(cc) {
        true
    } else {
        // The class takes some high characters and not others, so only a decode
        // can say whether a high byte continues the run, and a byte scan cannot
        // measure the run at all.
        return None;
    };
    let ranges = ascii_member_ranges(|b| cc.contains(b as char));
    if ranges.is_empty() {
        return None;
    }
    Some((ranges, include_high))
}

/// If a single-char loop's unit can be scanned with a SIMD `memchr`-style search,
/// describe how. Applies to `.` (any), `[^x]`, and small negated ASCII sets.
pub(super) fn loop_scan(unit: &SingleUnit) -> Option<ScanKind> {
    match unit {
        SingleUnit::Notone(c) if c.is_ascii() => Some(ScanKind::Stops(vec![*c as u8])),
        SingleUnit::Set(cc) => {
            if class_is_any(cc) {
                return Some(ScanKind::All);
            }
            if cc.negated && !cc.has_ops() {
                // A handful of stop bytes is best served by `memchr`; anything
                // else falls through to the range scan below rather than giving
                // up, so `[^a-e]` is still vectorized.
                let mut stops = Vec::new();
                let memchrable = cc.items.iter().all(|it| match it {
                    ClassItem::Range(lo, hi)
                        if lo.is_ascii() && hi.is_ascii() && (*hi as u8 - *lo as u8) <= 2 =>
                    {
                        for b in (*lo as u8)..=(*hi as u8) {
                            stops.push(b);
                        }
                        true
                    }
                    _ => false,
                });
                if memchrable && !stops.is_empty() && stops.len() <= 3 {
                    return Some(ScanKind::Stops(stops));
                }
            }
            // Anything the `memchr` arms could not take: positive ASCII classes
            // (`[a-z]+`, `\d+`, ASCII `\w+`) and negated classes with more stop
            // bytes than `memchr` handles (`[^a-z]+`).
            range_loop_scan(cc)
        }
        SingleUnit::One(c) if c.is_ascii() => Some(ScanKind::Ranges {
            ranges: vec![(*c as u8, *c as u8)],
            complement: true,
        }),
        _ => None,
    }
}

/// Whether a class matches every character (e.g. singleline `.`).
pub(super) fn class_is_any(cc: &CharClass) -> bool {
    if cc.negated || cc.has_ops() {
        return false;
    }
    cc.items
        .iter()
        .any(|it| matches!(it, ClassItem::Range(lo, hi) if *lo == '\u{0}' && *hi == '\u{10FFFF}'))
}

/// If `cc` (ignoring its negation flag) is a range-only class with no subtraction
/// whose members are all ASCII (< 128), return a 128-bit membership bitmap.
pub(super) fn ascii_bitmap(cc: &CharClass) -> Option<u128> {
    if cc.has_ops() {
        return None;
    }
    let mut mask: u128 = 0;
    for item in &cc.items {
        match item {
            ClassItem::Range(lo, hi) => {
                let (lo, hi) = (*lo as u32, *hi as u32);
                if hi >= 128 {
                    return None;
                }
                for cp in lo..=hi {
                    mask |= 1u128 << cp;
                }
            }
            ClassItem::Builtin(_) => return None,
        }
    }
    // Require at least two members; single chars are already handled as `One`.
    if mask.count_ones() < 2 {
        return None;
    }
    Some(mask)
}
