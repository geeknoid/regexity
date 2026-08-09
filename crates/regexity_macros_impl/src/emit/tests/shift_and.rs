//! Tests for the `RegexSet` Shift-And packer.
//!
//! Pins the exact return values of these helpers; see the module doc on the
//! parent for why the differential corpus cannot.

use crate::ast::{INFINITE, LoopKind, Node, SingleUnit};
use crate::char_class::{Builtin, CharClass, ClassItem};
use crate::emit::shift_and::{class_ascii_only_or_shorthand, plan};

use super::support::*;

/// This names `shift_and`'s predicate explicitly. It used to name a bare
/// `class_ascii_only`, which `use crate::emit::*` resolved to the *heuristics*
/// twin of the same name — so the packer's own predicate went untested, and its
/// one distinguishing case, the ASCII shorthands, was never exercised.
#[test]
fn class_ascii_only_or_shorthand_detects_pure_ascii_positive_classes() {
    assert!(class_ascii_only_or_shorthand(&cc(
        false,
        vec![range('a', 'z')]
    )));
    // Boundary: hi == 0x7F is still ASCII-only (< 0x80).
    assert!(class_ascii_only_or_shorthand(&cc(
        false,
        vec![range('a', '\u{7F}')]
    )));
    // Negated -> false; a range reaching non-ASCII -> false.
    assert!(!class_ascii_only_or_shorthand(&cc(
        true,
        vec![range('a', 'z')]
    )));
    assert!(!class_ascii_only_or_shorthand(&cc(
        false,
        vec![range('a', '\u{100}')]
    )));

    // What sets this predicate apart from the heuristics twin: the ASCII
    // shorthands are accepted, because a bitset can hold them.
    for b in [Builtin::AsciiDigit, Builtin::AsciiWord, Builtin::AsciiSpace] {
        assert!(class_ascii_only_or_shorthand(&cc(
            false,
            vec![ClassItem::Builtin(b)]
        )));
    }
    // A shorthand that reaches beyond ASCII is not.
    assert!(!class_ascii_only_or_shorthand(&cc(
        false,
        vec![ClassItem::Builtin(Builtin::Digit)]
    )));

    // Set operations contribute members `items` does not mention, so they are
    // declined here for the same reason as in the heuristics twin.
    let mut with_op = cc(false, vec![range('a', 'c')]);
    with_op.ops.push((
        crate::char_class::SetOp::SymmetricDifference,
        cc(false, vec![range('\u{e9}', '\u{e9}')]),
    ));
    assert!(!class_ascii_only_or_shorthand(&with_op));
}

#[test]
fn packs_two_wide_ascii_components() {
    let a = run('a', 'z', 8);
    let b = run('A', 'Z', 7);
    let p = plan([(0, &a), (3, &b)], false).expect("both components qualify");

    assert_eq!(p.init, 1 | (1 << 8), "one bit at each component's start");
    assert_eq!(
        p.patterns.iter().map(|q| q.index).collect::<Vec<_>>(),
        [0, 3],
        "component indices are carried through, not renumbered"
    );
    assert_eq!(p.ends(), (1 << 7) | (1 << 14));
    assert_eq!(p.table[b'a' as usize], 0xff, "8 lowercase positions");
    assert_eq!(p.table[b'A' as usize], 0x7f << 8, "7 uppercase positions");
    assert_eq!(p.table[b'0' as usize], 0, "no position accepts a digit");
    assert_eq!(p.table[0xC3], 0, "no position accepts a non-ASCII byte");
}

#[test]
fn declines_components_narrower_than_the_width_gate() {
    // Three positions each: packing these measured 17x slower than letting
    // each keep its own start scan. See `MIN_PACKED_WIDTH`.
    let a = run('a', 'z', 3);
    let b = run('A', 'Z', 3);
    assert!(plan([(0, &a), (1, &b)], false).is_none());
}

#[test]
fn declines_when_fewer_than_two_components_qualify() {
    let wide = run('a', 'z', 9);
    let narrow = run('A', 'Z', 2);
    assert!(plan([(0, &wide), (1, &narrow)], false).is_none());
    assert!(plan([(0, &wide)], false).is_none());
}

#[test]
fn a_byte_set_declines_non_ascii_and_negated_classes() {
    // A `[u8]` haystack has no character boundaries, so a class reaching
    // past ASCII cannot be stepped at all.
    let unicode = class_run(unicode_digit(), 8);
    let negated = class_run(not_lowercase(), 8);
    let ok = run('a', 'z', 8);
    assert!(plan([(0, &unicode), (1, &ok)], true).is_none());
    assert!(plan([(0, &negated), (1, &ok)], true).is_none());
}

#[test]
fn a_str_set_packs_non_ascii_and_negated_classes_with_a_wide_test() {
    let unicode = class_run(unicode_digit(), 8);
    let negated = class_run(not_lowercase(), 8);
    let p = plan([(0, &unicode), (1, &negated)], false).expect("both qualify for a str set");

    assert_eq!(
        p.wide.iter().map(|(bit, _)| *bit).collect::<Vec<_>>(),
        (0..16).collect::<Vec<_>>(),
        "every position of both components needs the run-time test"
    );
    // The ASCII half is still resolved at build time, exactly.
    assert_eq!(p.table[b'5' as usize], 0xffff, "a digit is in both classes");
    assert_eq!(
        p.table[b'm' as usize], 0,
        "a lowercase letter is in neither"
    );
    assert_eq!(p.table[b'!' as usize], 0xff << 8, "only the negated class");
    assert_eq!(
        p.table[0xC3], 0,
        "a raw byte is never consulted on this path"
    );
}

#[test]
fn an_ascii_only_packing_needs_no_wide_test() {
    let a = run('a', 'z', 8);
    let b = run('A', 'Z', 7);
    let p = plan([(0, &a), (1, &b)], false).expect("both qualify");
    assert!(
        p.wide.is_empty(),
        "the byte-stepped pass must stay available"
    );
}

#[test]
fn a_non_ascii_literal_is_packed_as_a_wide_position() {
    let mut cc = CharClass::empty();
    cc.push_range('a', 'z');
    let a = Node::Concatenate(vec![Node::Multi("caf\u{e9}".to_string()), class_run(cc, 4)]);
    let b = run('A', 'Z', 8);
    let p = plan([(0, &a), (1, &b)], false).expect("both qualify");
    assert_eq!(
        p.wide.iter().map(|(bit, _)| *bit).collect::<Vec<_>>(),
        [3],
        "only the `\u{e9}` position leaves ASCII"
    );
    assert_eq!(
        p.table[b'c' as usize], 0b1111_0001,
        "the literal's own position plus the four `[a-z]` positions"
    );
    assert_eq!(p.table[0xC3], 0);
}

#[test]
fn declines_variable_width_and_unbounded_repeats() {
    let unbounded = Node::SingleLoop {
        unit: SingleUnit::Set(CharClass {
            negated: false,
            items: vec![ClassItem::Range('a', 'z')],
            ops: Vec::new(),
        }),
        min: 6,
        max: INFINITE,
        kind: LoopKind::Greedy,
    };
    let ranged = Node::SingleLoop {
        unit: SingleUnit::Set(CharClass {
            negated: false,
            items: vec![ClassItem::Range('a', 'z')],
            ops: Vec::new(),
        }),
        min: 6,
        max: 9,
        kind: LoopKind::Greedy,
    };
    let ok = run('a', 'z', 8);
    assert!(plan([(0, &unbounded), (1, &ok)], false).is_none());
    assert!(plan([(0, &ranged), (1, &ok)], false).is_none());
}

#[test]
fn skips_components_that_would_overflow_the_word() {
    // 40 + 40 fits; the third would take the total to 120, so it is dropped
    // rather than truncated.
    let a = run('a', 'z', 40);
    let b = run('A', 'Z', 24);
    let c = run('0', '9', 40);
    let p = plan([(0, &a), (1, &b), (2, &c)], false).expect("first two fit exactly");
    assert_eq!(
        p.patterns.iter().map(|q| q.index).collect::<Vec<_>>(),
        [0, 1]
    );
    assert_eq!(p.patterns[1].end_bit, 63, "the word is filled to the top");
}

/// The packed-state ceiling, in both of the places that enforce it.
///
/// Shift-And carries one bit per position in a `u64`, so 64 positions is a hard
/// limit rather than a tuning knob: one more would shift a bit off the end and
/// silently stop matching that component. `flatten` checks it while expanding a
/// counted repeat -- which is the only construct that can blow the budget from
/// a short pattern -- and `plan` checks the running total across components.
///
/// `plan`'s half was already covered by
/// [`skips_components_that_would_overflow_the_word`]; `flatten`'s was not, and
/// it is the one a counted repeat reaches. Note the asymmetry: `plan`'s check
/// changes the answer, while `flatten`'s only changes how long reaching it
/// takes, so the case below is sized so that "how long" is the difference
/// between a millisecond and never.
#[test]
fn the_packed_state_ceiling_is_enforced_while_expanding_and_while_packing() {
    let rep = |n: u32| Node::SingleLoop {
        unit: SingleUnit::One('a'),
        min: n,
        max: n,
        kind: LoopKind::Greedy,
    };

    // Two components of 32 positions each exactly fill the budget.
    let a32 = rep(32);
    let b32 = rep(32);
    assert!(plan([(0usize, &a32), (1usize, &b32)], false).is_some());

    // One more position and the second component is dropped, which leaves fewer
    // than two and no plan at all.
    let b33 = rep(33);
    assert!(plan([(0usize, &a32), (1usize, &b33)], false).is_none());

    // A single component past the ceiling is refused while it is being
    // expanded, not after. The final `out.len() <= MAX_PACKED_STATES` check
    // would reach the same *answer*, so the early return is a bound on work
    // rather than on the result -- and the only way to see it is to ask for a
    // repeat whose expansion would not finish. Without the early return this
    // allocates 400 million position sets; with it, 64.
    let huge = rep(400_000_000);
    let ok = rep(8);
    assert!(plan([(0usize, &huge), (1usize, &ok)], false).is_none());
    // ...and the same pair with the huge component shrunk to fit does plan, so
    // the refusal is about the ceiling and not about the shape.
    let fits = rep(56);
    assert!(plan([(0usize, &fits), (1usize, &ok)], false).is_some());
}
