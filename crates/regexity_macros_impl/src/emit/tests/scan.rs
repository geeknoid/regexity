//! Tests for the byte-scanning policies handed to `memchr` and SIMD.
//!
//! Pins the exact return values of these helpers; see the module doc on the
//! parent for why the differential corpus cannot.

use quote::quote;

use crate::ast::{Node, SingleUnit};
use crate::char_class::{Builtin, CharClass, ClassItem, SetOp};
use crate::emit::*;

use super::support::*;

/// `scan_to`'s scalar `_` arm (four or more stop bytes) must stay unreachable
/// from generated code: both emitters that can call it cap the byte set at
/// three, which is exactly what `memchr` accelerates. Building a
/// `RangeScanner` per call instead would repeat the measured regression
/// recorded for two-stage high-byte scans, so the cap is the design, and this
/// test fails if either emitter's bound is raised without revisiting it.
#[test]
fn generated_scan_to_never_exceeds_three_stops() {
    // Every negated ASCII class, over every range the emitter will consider.
    for lo in 0u8..0x80 {
        for hi in lo..0x80 {
            let unit = SingleUnit::Set(cc(true, vec![range(lo as char, hi as char)]));
            if let Some(ScanKind::Stops(stops)) = loop_scan(&unit) {
                assert!(
                    stops.len() <= 3,
                    "[^\\x{lo:02x}-\\x{hi:02x}] produced {} stops",
                    stops.len()
                );
            }
        }
    }
    // Every single-byte `Notone` yields exactly one stop.
    for b in 0u8..0x80 {
        if let Some(ScanKind::Stops(stops)) = loop_scan(&SingleUnit::Notone(b as char)) {
            assert_eq!(stops.len(), 1);
        }
    }
    // The trailing class-pair prefilter is the only other `scan_to` caller,
    // and it scans C2, which `single_class_ascii_bytes` caps at three.
    for hi in 0u8..0x80 {
        let c2 = Node::Set(cc(false, vec![range(0 as char, hi as char)]));
        if let Some(bytes) = single_class_ascii_bytes(&c2, 3) {
            assert!(bytes.len() <= 3);
        }
    }
}

#[test]
fn loop_scan_describes_memchr_scannable_units() {
    // ASCII `[^,]` scans for the single stop byte.
    assert_eq!(
        loop_scan(&SingleUnit::Notone(',')),
        Some(ScanKind::Stops(vec![b',']))
    );
    // A non-ASCII `Notone` is NOT byte-scannable (would truncate the char).
    assert_eq!(loop_scan(&SingleUnit::Notone('é')), None);
    // A full-range class scans to end of input.
    assert_eq!(
        loop_scan(&SingleUnit::Set(cc(
            false,
            vec![range('\u{0}', '\u{10FFFF}')]
        ))),
        Some(ScanKind::All)
    );
    // A narrow negated ASCII range becomes its explicit stop bytes.
    assert_eq!(
        loop_scan(&SingleUnit::Set(cc(true, vec![range('a', 'c')]))),
        Some(ScanKind::Stops(vec![b'a', b'b', b'c']))
    );
    // A range whose truncated-byte width is exactly 2 (`[\x00-\x02]` negated),
    // exercising the `<= 2` bound with a low `lo` (would divide-by-zero if `-`
    // became `/`).
    assert_eq!(
        loop_scan(&SingleUnit::Set(cc(true, vec![range('\u{0}', '\u{2}')]))),
        Some(ScanKind::Stops(vec![0, 1, 2]))
    );
    // A negated set with more than three stop bytes is past what `memchr`
    // handles, so it falls through to a range scan for the first inner member.
    assert_eq!(
        loop_scan(&SingleUnit::Set(cc(
            true,
            vec![range('a', 'b'), range('x', 'y'), range('0', '1')]
        ))),
        Some(ScanKind::Ranges {
            ranges: vec![(b'0', b'1'), (b'a', b'b'), (b'x', b'y')],
            complement: false,
        })
    );
    // A non-ASCII negated range must NOT be scanned (truncation hazard).
    assert_eq!(
        loop_scan(&SingleUnit::Set(cc(true, vec![range('α', 'γ')]))),
        None
    );
    // A leading-ASCII / trailing-non-ASCII range must NOT be scanned.
    assert_eq!(
        loop_scan(&SingleUnit::Set(cc(true, vec![range('\u{7E}', '\u{80}')]))),
        None
    );
    // A negated range wider than 2 stop bytes uses a range scan instead.
    assert_eq!(
        loop_scan(&SingleUnit::Set(cc(true, vec![range('a', 'e')]))),
        Some(ScanKind::Ranges {
            ranges: vec![(b'a', b'e')],
            complement: false,
        })
    );
    // A positive ASCII-only class scans for the first NON-member.
    assert_eq!(
        loop_scan(&SingleUnit::Set(cc(false, vec![range('a', 'c')]))),
        Some(ScanKind::Ranges {
            ranges: vec![(b'a', b'c')],
            complement: true,
        })
    );
    // A single ASCII char is just a one-range positive class.
    assert_eq!(
        loop_scan(&SingleUnit::One('a')),
        Some(ScanKind::Ranges {
            ranges: vec![(b'a', b'a')],
            complement: true,
        })
    );
    // ...but a non-ASCII one is not byte-scannable.
    assert_eq!(loop_scan(&SingleUnit::One('é')), None);
}

/// A range scan is only sound when the class treats *every* byte `>= 0x80` the
/// same way, so the byte that ends the run is always a `char` boundary.
///
/// Classes that split the high range could be handled by decoding each high
/// candidate, but that was measured and is slower than the scalar loop; see
/// the comment in `range_loop_scan`.
#[test]
fn loop_scan_refuses_classes_that_split_the_high_range() {
    // Unicode `\w` matches some non-ASCII (`é`) but not others (`!`), so no
    // pure byte scan can find where the run ends.
    assert_eq!(
        loop_scan(&SingleUnit::Set(cc(
            false,
            vec![ClassItem::Builtin(Builtin::Word)]
        ))),
        None
    );
    // Same for its negation.
    assert_eq!(
        loop_scan(&SingleUnit::Set(cc(
            false,
            vec![ClassItem::Builtin(Builtin::NotWord)]
        ))),
        None
    );
    // The ASCII-mode forms are decidable: `(?-u)\w` is ASCII-only...
    assert_eq!(
        loop_scan(&SingleUnit::Set(cc(
            false,
            vec![ClassItem::Builtin(Builtin::AsciiWord)]
        ))),
        Some(ScanKind::Ranges {
            ranges: vec![(b'0', b'9'), (b'A', b'Z'), (b'_', b'_'), (b'a', b'z')],
            complement: true,
        })
    );
    // ...and `(?-u)\W` matches every non-ASCII byte, so only an ASCII word
    // byte can stop the run.
    assert_eq!(
        loop_scan(&SingleUnit::Set(cc(
            false,
            vec![ClassItem::Builtin(Builtin::AsciiNotWord)]
        ))),
        Some(ScanKind::Ranges {
            ranges: vec![(b'0', b'9'), (b'A', b'Z'), (b'_', b'_'), (b'a', b'z')],
            complement: false,
        })
    );
    // A `\p{..}` category's ASCII membership is only approximated at compile
    // time, so it must not drive a scan in any form -- not even the two-stage
    // one, whose ASCII stop ranges would be wrong.
    assert_eq!(
        loop_scan(&SingleUnit::Set(cc(
            true,
            vec![ClassItem::Builtin(Builtin::UnicodeCategory("Sc".into()))]
        ))),
        None
    );
}

#[test]
fn class_is_any_only_true_for_universal_positive_class() {
    assert!(class_is_any(&cc(false, vec![range('\u{0}', '\u{10FFFF}')])));
    // A negated universal class matches nothing.
    assert!(!class_is_any(&cc(true, vec![range('\u{0}', '\u{10FFFF}')])));
    assert!(!class_is_any(&cc(false, vec![range('a', 'z')])));
    let mut sub = cc(false, vec![range('\u{0}', '\u{10FFFF}')]);
    sub.ops.push((SetOp::Difference, CharClass::single('a')));
    assert!(!class_is_any(&sub));
}

#[test]
fn ascii_bitmap_builds_exact_membership_masks() {
    // Two disjoint members: exact bits set.
    assert_eq!(
        ascii_bitmap(&cc(false, vec![range('a', 'a'), range('c', 'c')])),
        Some((1u128 << 97) | (1u128 << 99))
    );
    // A three-member range.
    assert_eq!(
        ascii_bitmap(&cc(false, vec![range('a', 'c')])),
        Some((1u128 << 97) | (1u128 << 98) | (1u128 << 99))
    );
    // Fewer than two members: single chars are handled as `One`, so `None`.
    assert_eq!(ascii_bitmap(&cc(false, vec![range('a', 'a')])), None);
    // Non-ASCII members disqualify the bitmap.
    assert_eq!(ascii_bitmap(&cc(false, vec![range('a', '\u{80}')])), None);
    // A builtin item disqualifies it.
    assert_eq!(
        ascii_bitmap(&cc(false, vec![ClassItem::Builtin(Builtin::Digit)])),
        None
    );
    // A subtraction disqualifies it.
    let mut sub = cc(false, vec![range('a', 'c')]);
    sub.ops.push((SetOp::Difference, CharClass::single('b')));
    assert_eq!(ascii_bitmap(&sub), None);
}

#[test]
fn case_folding_helper_picks_the_ascii_variant_without_unicode() {
    let rt = quote! { rt };
    assert_eq!(
        case_folding_helper(&rt, true).to_string(),
        quote! { rt::ascii_case_folded_any }.to_string()
    );
    assert_eq!(
        case_folding_helper(&rt, false).to_string(),
        quote! { rt::case_folded_any }.to_string()
    );
}

/// [`class_run_ranges`]'s three refusals.
///
/// A run scan measures a run of class members by scanning bytes, so it is only
/// sound when the class treats every byte `>= 0x80` the same way and when its
/// ASCII membership is exact in *both* directions -- under-reporting ends a run
/// early and could skip a real match start.
#[test]
fn class_run_ranges_refuses_what_a_byte_scan_cannot_measure() {
    // Pure ASCII: no high byte continues a run, so `include_high` is false.
    assert_eq!(
        class_run_ranges(&cc(false, vec![ClassItem::Range('a', 'z')])),
        Some((vec![(b'a', b'z')], false))
    );
    // Matches every non-ASCII character, so a byte run is at least as long as
    // the character run, and over-reporting only wastes a candidate.
    assert_eq!(
        class_run_ranges(&cc(false, vec![ClassItem::Builtin(Builtin::AsciiNotWord)])),
        Some((
            vec![
                (0, b'/'),
                (b':', b'@'),
                (b'[', b'^'),
                (b'`', b'`'),
                (b'{', 0x7f)
            ],
            true
        ))
    );

    // Refusal one: ASCII membership is not exact, because a case-folded
    // built-in closes over the fold orbits at match time.
    //
    // The class is unioned with the whole high range so that it is uniform on
    // high bytes -- `include_high` would be true -- which leaves the exactness
    // test as the only thing that can say no. Without that, the high-character
    // refusal below would answer first and the two would be indistinguishable.
    assert_eq!(
        class_run_ranges(&cc(
            false,
            vec![
                ClassItem::Range('a', 'z'),
                ClassItem::Builtin(Builtin::CaseFolded {
                    inner: Box::new(Builtin::UnicodeCategory("Sc".into())),
                    ascii: false,
                    negated: false,
                }),
                ClassItem::Range('\u{80}', '\u{10ffff}'),
            ]
        )),
        None
    );
    // ...and the same class without it is admitted, so the refusal is about the
    // folding and not about the shape.
    assert_eq!(
        class_run_ranges(&cc(
            false,
            vec![
                ClassItem::Range('a', 'z'),
                ClassItem::Range('\u{80}', '\u{10ffff}'),
            ]
        )),
        Some((vec![(b'a', b'z')], true))
    );
    // A plain `\p{...}` category, by contrast, is now admitted: its build-time
    // membership is the runtime's own, so `$` really is the only ASCII member
    // of `\p{Sc}` and the scan may have it. This used to be refused, and the
    // refusal cost a prefilter on every pattern with a category in it.
    assert_eq!(
        class_run_ranges(&cc(
            false,
            vec![
                ClassItem::Range('a', 'z'),
                ClassItem::Builtin(Builtin::UnicodeCategory("Sc".into())),
                ClassItem::Range('\u{80}', '\u{10ffff}'),
            ]
        )),
        Some((vec![(b'$', b'$'), (b'a', b'z')], true))
    );
    // Refusal two: the class takes some high characters and not others, so only
    // a decode can say whether a high byte continues the run. Unicode `\w`
    // matches `é` but not `!`.
    assert_eq!(
        class_run_ranges(&cc(false, vec![ClassItem::Builtin(Builtin::Word)])),
        None
    );
    // Refusal three: no ASCII member at all, so there are no ranges to scan.
    // `[^\x00-\x7f]` is every non-ASCII character and nothing else.
    assert_eq!(
        class_run_ranges(&cc(true, vec![ClassItem::Range('\0', '\u{7f}')])),
        None
    );
}

/// [`range_loop_scan`]'s empty-ranges refusal, at both ends of the class
/// lattice.
///
/// A `RangeScanner` over no ranges finds nothing, so it would report every run
/// as ending immediately -- a missed match rather than a slow one. Both classes
/// here are degenerate, and both are reachable: a set-operation class can
/// reduce to either.
#[test]
fn range_loop_scan_refuses_a_class_with_no_ranges_to_scan() {
    // Matches nothing. No high byte matches either, so the scan would look for
    // the first ASCII non-member -- and every byte is one.
    assert_eq!(range_loop_scan(&cc(false, vec![])), None);
    // Matches everything. Every high byte matches, so the scan would look for
    // the first ASCII non-member -- and there is none.
    assert_eq!(range_loop_scan(&cc(true, vec![])), None);
    // The neighbouring non-degenerate classes are both decidable, so the
    // refusal is about emptiness and not about these shapes.
    assert!(range_loop_scan(&cc(false, vec![ClassItem::Range('a', 'z')])).is_some());
    assert!(range_loop_scan(&cc(true, vec![ClassItem::Range('a', 'z')])).is_some());
}
