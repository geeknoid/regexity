//! Tests for the emitted matcher body: loops, switches and range tests.
//!
//! Pins the exact return values of these helpers; see the module doc on the
//! parent for why the differential corpus cannot.

use proc_macro2::{Ident, Span};
use quote::quote;

use crate::ast::{INFINITE, LoopKind, Node, SingleUnit};
use crate::char_class::{CharClass, ClassItem};
use crate::emit::*;

use super::support::*;

#[test]
fn alloc_slot_hands_out_increasing_slots() {
    let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 3);
    assert_eq!(em.alloc_slot().index(), 3);
    assert_eq!(em.alloc_slot().index(), 4);
    assert_eq!(em.alloc_slot().index(), 5);
}

#[test]
fn corrupt_capture_slot_request_is_rejected_before_tokens_are_emitted() {
    let em = Emitter::new(quote! { ::regexity }, Dir::Forward, 2);
    let error = em
        .capture_slot(2)
        .expect_err("slot 2 is outside a two-slot operation layout");
    assert!(error.contains("not present in this operation's 2-slot layout"));
}

#[test]
fn build_next_start_uses_direct_find_for_ascii_only_first_set() {
    let rt = quote! { ::regexity };
    // `[A-Z]z`: first set is a sparse ASCII-only 26-byte class -> a single
    // `RangeScanner` find with no high-byte decode loop (`!include_high` branch).
    let root = Node::Concatenate(vec![
        Node::Set(cc(false, vec![range('A', 'Z')])),
        Node::One('z'),
    ]);
    let scan = build_next_start(&Emitter::new(rt.clone(), Dir::Forward, 1), &root, &rt);
    let s = format!("{} {}", scan.prep, scan.body);
    assert!(s.contains("find"), "{s}");
    assert!(!s.contains("loop"), "{s}");
}

#[test]
fn try_emit_switch_dispatches_multi_branch_distinct_first_bytes() {
    let cont = Ident::new("cont", Span::call_site());
    // Two distinct ASCII first bytes -> a switch is emitted.
    let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
    assert!(
        em.try_emit_switch(&[Node::One('a'), Node::One('b')], &cont)
            .is_some()
    );
    // Three distinct -> still a switch.
    let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
    assert!(
        em.try_emit_switch(&[Node::One('a'), Node::One('b'), Node::One('c')], &cont)
            .is_some()
    );
    // Fewer than two branches -> no switch.
    let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
    assert!(em.try_emit_switch(&[Node::One('a')], &cont).is_none());
    // Branches sharing a first byte -> no switch.
    let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
    assert!(
        em.try_emit_switch(&[Node::One('a'), Node::Multi("ab".into())], &cont)
            .is_none()
    );
    // Backward direction never switches.
    let mut em = Emitter::new(quote! { ::regexity }, Dir::Backward, 1);
    assert!(
        em.try_emit_switch(&[Node::One('a'), Node::One('b')], &cont)
            .is_none()
    );
}

#[test]
fn try_emit_switch_refines_shared_first_bytes_with_the_second_byte() {
    let cont = Ident::new("cont", Span::call_site());
    let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
    let branches = [
        Node::Multi("alpha".into()),
        Node::Multi("amber".into()),
        Node::Multi("beta".into()),
    ];
    assert!(em.try_emit_switch(&branches, &cont).is_some());
    let funcs = &em.funcs;
    let emitted = quote! { #( #funcs )* }.to_string();
    assert!(emitted.contains("bytes [pos + 1"), "{emitted}");
    assert!(emitted.contains("108 =>"), "{emitted}");
    assert!(emitted.contains("109 =>"), "{emitted}");
}

#[test]
fn item_test_uses_equality_for_single_char_ranges() {
    let em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
    // `lo == hi` emits an equality test, not a range `contains`.
    let single = em.item_test(&range('a', 'a'), &quote!(ch)).to_string();
    assert!(
        single.contains("=="),
        "single-char item test should use `==`: {single}"
    );
    assert!(
        !single.contains("contains"),
        "single-char item test should not use a range: {single}"
    );
    // A real range still uses `contains`.
    let ranged = em.item_test(&range('a', 'z'), &quote!(ch)).to_string();
    assert!(
        ranged.contains("contains"),
        "range item test should use `contains`: {ranged}"
    );
}

#[test]
fn small_non_ascii_literal_set_compares_utf8_directly() {
    let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
    let cont = em.accept_ident();
    let variants = cc(
        false,
        vec![range('о', 'о'), range('О', 'О'), range('ᲂ', 'ᲂ')],
    );
    let _ = em.emit_set(&variants, &cont);
    let src: String = em.funcs.iter().map(ToString::to_string).collect();
    assert!(src.contains("starts_with"), "{src}");
    assert!(!src.contains("decode_char"), "{src}");
}

#[test]
fn single_loop_min_zero_emits_no_min_check() {
    // `a*` (min 0) must not emit a `count < 0` guard; the `min > 0` gate keeps it out.
    let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
    let cont = em.accept_ident();
    let _ = em.emit_single_loop(&SingleUnit::One('a'), 0, INFINITE, LoopKind::Greedy, &cont);
    let src: String = em.funcs.iter().map(ToString::to_string).collect();
    assert!(
        !src.contains("count < 0"),
        "min-0 loop must not emit a min check: {src}"
    );
    // `a{2,}` (min 2) does emit an equivalent vectorized length guard.
    let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
    let cont = em.accept_ident();
    let _ = em.emit_single_loop(&SingleUnit::One('a'), 2, INFINITE, LoopKind::Greedy, &cont);
    let src: String = em.funcs.iter().map(ToString::to_string).collect();
    assert!(
        src.contains("end - pos < 2"),
        "min-2 loop must emit a min check: {src}"
    );
}

#[test]
fn sparse_empty_atomic_loop_checks_one_byte_before_scanning() {
    let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
    let cont = em.accept_ident();
    let whitespace = SingleUnit::Set(cc(false, vec![range('\t', '\r'), range(' ', ' ')]));
    let _ = em.emit_single_loop(&whitespace, 0, INFINITE, LoopKind::Atomic, &cont);
    let src: String = em.funcs.iter().map(ToString::to_string).collect();
    assert!(src.contains("let byte = bytes [pos]"), "{src}");

    let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
    let cont = em.accept_ident();
    let lowercase = SingleUnit::Set(cc(false, vec![range('a', 'z')]));
    let _ = em.emit_single_loop(&lowercase, 0, INFINITE, LoopKind::Atomic, &cont);
    let src: String = em.funcs.iter().map(ToString::to_string).collect();
    assert!(!src.contains("let byte = bytes [pos]"), "{src}");
}

#[test]
fn atomic_general_loop_uses_strict_progress() {
    // The atomic general loop's progress guard must be strict (`np > p`); a `>=`
    // would treat empty iterations as progress and spin forever.
    let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
    let cont = em.accept_ident();
    let _ = em.emit_atomic_general_loop(
        &Node::Concatenate(vec![Node::One('a'), Node::One('b')]),
        0,
        INFINITE,
        &cont,
    );
    let src: String = em.funcs.iter().map(ToString::to_string).collect();
    assert!(
        src.contains("np > p"),
        "atomic loop must use strict progress: {src}"
    );
    assert!(
        !src.contains("np >= p"),
        "atomic loop must not use `>=` progress: {src}"
    );
}

#[test]
fn bounded_general_loop_unrolls_to_the_limit_then_counts() {
    // Exactly `MAX_UNROLL` optional layers still unrolls; one more switches to
    // the counter. A `>=` boundary would count one case too early, and no
    // behavioural test could tell the two shapes apart -- they differ only in
    // emitted code, so the boundary has to be asserted on the code itself.
    let emit = |min, max| {
        let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
        let cont = em.accept_ident();
        em.emit_bounded_general_loop(
            &Node::Concatenate(vec![Node::One('a'), Node::One('b')]),
            min,
            max,
            LoopKind::Greedy,
            &cont,
        );
        em.funcs.iter().map(ToString::to_string).collect::<String>()
    };
    // The counted form has two drivers: `iloop` when the body qualifies for
    // iteration and `rep_entry` when it does not. `ab` qualifies, so asserting
    // on `rep_entry` alone would now read "still unrolled" for a loop that had
    // simply changed drivers. The boundary is about unrolling, so ask about
    // whichever counter it produced.
    let counted = |src: String| src.contains("rep_entry") || src.contains("iloop");
    assert!(!counted(emit(0, MAX_UNROLL)));
    assert!(counted(emit(0, MAX_UNROLL + 1)));
    // The bound past the limit is no longer an error at all.
    assert!(counted(emit(2, 1000)));
    // And this body does take the iterative driver, so a regression that sent
    // every counted loop back to recursion would show up here rather than
    // hiding inside the `||` above.
    assert!(emit(2, 1000).contains("iloop"));
}

#[test]
fn single_loop_vectorizes_scannable_min0_unit() {
    // `[^,]*` (min 0, greedy, scannable `Notone`) must take the vectorized
    // `scan_to` path; the `min <= 1` gate flipping to `min > 1` would route the
    // min-0 case to the scalar `decode_char`/`count` loop instead.
    let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
    let cont = em.accept_ident();
    let _ = em.emit_single_loop(
        &SingleUnit::Notone(','),
        0,
        INFINITE,
        LoopKind::Greedy,
        &cont,
    );
    let src: String = em.funcs.iter().map(ToString::to_string).collect();
    assert!(
        src.contains("scan_to"),
        "min-0 scannable loop must vectorize: {src}"
    );
}

#[test]
fn greedy_vectorized_loop_scans_back_to_suffix_candidates() {
    let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
    let accept = em.accept_ident();
    let root = Node::Concatenate(vec![
        Node::SingleLoop {
            unit: SingleUnit::Notone('\n'),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy,
        },
        Node::One('='),
    ]);
    let _ = em.emit(&root, &accept);
    let src: String = em.funcs.iter().map(ToString::to_string).collect();
    assert!(
        src.contains("scan_back_to") && src.contains("61u8"),
        "greedy give-back must scan to possible suffix starts: {src}"
    );
}

#[test]
fn greedy_vectorized_loop_scans_forward_when_suffix_absorbs_the_run() {
    let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
    let accept = em.accept_ident();
    let any = SingleUnit::Notone('\n');
    let root = Node::Concatenate(vec![
        Node::SingleLoop {
            unit: any.clone(),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy,
        },
        Node::One('='),
        Node::SingleLoop {
            unit: any,
            min: 0,
            max: INFINITE,
            kind: LoopKind::Atomic,
        },
    ]);
    let _ = em.emit(&root, &accept);
    let src: String = em.funcs.iter().map(ToString::to_string).collect();
    assert!(
        src.contains("from = p + 1") && !src.contains("scan_back_to"),
        "an absorbing capture-free suffix may try candidates forward: {src}"
    );
}

#[test]
fn greedy_vectorized_loop_preserves_observable_or_cross_run_order() {
    let emit = |middle: Node| {
        let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 2);
        let accept = em.accept_ident();
        let any = SingleUnit::Notone('\n');
        let root = Node::Concatenate(vec![
            Node::SingleLoop {
                unit: any.clone(),
                min: 0,
                max: INFINITE,
                kind: LoopKind::Greedy,
            },
            middle,
            Node::SingleLoop {
                unit: any,
                min: 0,
                max: INFINITE,
                kind: LoopKind::Atomic,
            },
        ]);
        let _ = em.emit(&root, &accept);
        em.funcs.iter().map(ToString::to_string).collect::<String>()
    };
    assert!(emit(Node::One('\n')).contains("scan_back_to"));
    assert!(
        emit(Node::Capture {
            number: 1,
            name: None,
            child: Box::new(Node::One('=')),
        })
        .contains("scan_back_to")
    );
}

#[test]
fn single_loop_lazy_max_stop_tracks_finiteness() {
    // A lazy `a+?` (max INFINITE) must NOT emit a `count == <max>` stop; a
    // `max == INFINITE`->`!=` flip injects a spurious `count == u32::MAX` cap.
    let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
    let cont = em.accept_ident();
    let _ = em.emit_single_loop(&SingleUnit::One('a'), 1, INFINITE, LoopKind::Lazy, &cont);
    let src: String = em.funcs.iter().map(ToString::to_string).collect();
    assert!(
        !src.contains("4294967295"),
        "infinite lazy loop must not cap: {src}"
    );
    // A bounded lazy `a{1,3}?` DOES emit its `count == 3` stop.
    let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
    let cont = em.accept_ident();
    let _ = em.emit_single_loop(&SingleUnit::One('a'), 1, 3, LoopKind::Lazy, &cont);
    let src: String = em.funcs.iter().map(ToString::to_string).collect();
    assert!(
        src.contains("count == 3"),
        "bounded lazy loop must emit its max stop: {src}"
    );
}

/// Byte mode reads one byte at a time, so no code-point decoding may survive
/// into the generated code -- a stray `decode_char` would read past a byte
/// boundary and could panic on a haystack that is not valid UTF-8.
#[test]
fn byte_mode_emits_no_utf8_decoding() {
    for (dir, kind) in [
        (Dir::Forward, LoopKind::Greedy),
        (Dir::Forward, LoopKind::Lazy),
        (Dir::Forward, LoopKind::Atomic),
        (Dir::Backward, LoopKind::Greedy),
        (Dir::Backward, LoopKind::Lazy),
        (Dir::Backward, LoopKind::Atomic),
    ] {
        let mut em = Emitter::new(quote! { ::regexity }, dir, 1);
        em.bytes = true;
        let cont = em.accept_ident();
        // A non-ASCII-decidable unit so the scalar path is taken as well.
        let _ = em.emit_single_loop(&SingleUnit::One('a'), 1, INFINITE, kind, &cont);
        // The SIMD path only serves forward greedy/atomic loops.
        if matches!(kind, LoopKind::Greedy | LoopKind::Atomic) {
            let _ = em.emit_vectorized_loop(ScanKind::Stops(vec![b',']), 1, INFINITE, kind, &cont);
        }
        let src: String = em.funcs.iter().map(ToString::to_string).collect();
        assert!(
            !src.contains("decode_char") && !src.contains("prev_char_boundary"),
            "byte mode must not decode ({kind:?}): {src}"
        );
    }
}

#[test]
fn vectorized_greedy_floor_tracks_min() {
    // A greedy `[^,]+` (min 1) computes a floor one char past `pos` (reads a char
    // via `decode_char`); the `min == 1`->`!=` flip would use the bare `pos` floor.
    let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
    let cont = em.accept_ident();
    let _ = em.emit_vectorized_loop(
        ScanKind::Stops(vec![b',']),
        1,
        INFINITE,
        LoopKind::Greedy,
        &cont,
    );
    let src: String = em.funcs.iter().map(ToString::to_string).collect();
    assert!(
        src.contains("decode_char"),
        "min-1 greedy floor must step a char: {src}"
    );
    // `[^,]*` (min 0) uses the bare `pos` floor: no char decode at the floor.
    let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
    let cont = em.accept_ident();
    let _ = em.emit_vectorized_loop(
        ScanKind::Stops(vec![b',']),
        0,
        INFINITE,
        LoopKind::Greedy,
        &cont,
    );
    let src: String = em.funcs.iter().map(ToString::to_string).collect();
    assert!(
        !src.contains("decode_char"),
        "min-0 greedy floor must be bare `pos`: {src}"
    );
}

#[test]
fn finite_vectorized_scans_respect_byte_and_utf8_width_budgets() {
    for (bytes, scan, width) in [
        (false, ScanKind::Stops(vec![b'/']), 4),
        (true, ScanKind::Stops(vec![b'/']), 1),
        (
            false,
            ScanKind::Ranges {
                ranges: vec![(b'a', b'z')],
                complement: true,
            },
            1,
        ),
        (
            false,
            ScanKind::Ranges {
                ranges: vec![(b',', b'/')],
                complement: false,
            },
            4,
        ),
    ] {
        let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
        em.bytes = bytes;
        let cont = em.accept_ident();
        let _ = em.emit_vectorized_loop(scan, 1, 50, LoopKind::Greedy, &cont);
        let src: String = em.funcs.iter().map(ToString::to_string).collect();
        let src = src.replace(' ', "");
        assert!(src.contains(&format!("50usize.saturating_mul({width}usize)")));
        assert!(src.contains(".max(32usize)"));
        assert!(src.contains("bytes.len()>scan_budget.saturating_mul(2usize)"));
        assert!(src.contains("bytes.len().saturating_sub(pos)>scan_budget"));
        assert!(src.contains("&bytes[..pos+scan_budget]"));
        if width == 1 {
            assert!(!src.contains("letmutc=0usize"));
        }
        assert!(src.contains("scan_bytes,pos"));
        assert!(!src.contains("unwrap_or(bytes.len())"));
        assert!(src.contains(&format!("{cont}(bytes,caps,")));
    }
    for (scan, max) in [(ScanKind::Stops(vec![b'/']), INFINITE), (ScanKind::All, 50)] {
        let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
        let cont = em.accept_ident();
        let _ = em.emit_vectorized_loop(scan, 1, max, LoopKind::Greedy, &cont);
        let src: String = em.funcs.iter().map(ToString::to_string).collect();
        assert!(!src.contains("scan_limit"));
    }
}

#[test]
fn previous_character_steps_keep_zero_and_utf8_fallbacks() {
    let mut em = Emitter::new(quote! { ::regexity }, Dir::Backward, 1);
    let src = em
        .prev_start_of(&quote! { pos }, true)
        .to_string()
        .replace(' ', "");
    assert!(src.contains("ifpos==0"));
    assert!(src.contains("bytes[pos-1]<0x80"));
    assert!(src.contains("prev_char_boundary(bytes,pos-1)"));
    em.dir = Dir::Forward;
    let src = em
        .prev_start_of(&quote! { pos }, false)
        .to_string()
        .replace(' ', "");
    assert!(src.ends_with("::prev_char_boundary(bytes,pos)"));
    assert!(!src.contains("bytes[pos-1]"));
    let src = em
        .prev_start_of(&quote! { pos }, true)
        .to_string()
        .replace(' ', "");
    assert!(src.contains("bytes[pos-1]<0x80"));
    em.bytes = true;
    assert_eq!(
        em.prev_start_of(&quote! { pos }, true)
            .to_string()
            .replace(' ', ""),
        "pos-1"
    );
}

#[test]
fn fast_previous_steps_are_scoped_by_loop_direction_and_bound() {
    for dir in [Dir::Forward, Dir::Backward] {
        for max in [4, INFINITE] {
            for vectorized in [false, true] {
                let mut em = Emitter::new(quote! { ::regexity }, dir, 1);
                let cont = em.accept_ident();
                if vectorized {
                    em.emit_vectorized_loop(
                        ScanKind::Stops(vec![b'/']),
                        1,
                        max,
                        LoopKind::Greedy,
                        &cont,
                    );
                } else {
                    em.emit_single_loop(&SingleUnit::Notone('/'), 2, max, LoopKind::Greedy, &cont);
                }
                let src = em.funcs.iter().map(ToString::to_string).collect::<String>();
                let src = src.replace(' ', "");
                assert_eq!(
                    src.contains("bytes[p-1]<0x80") || src.contains("bytes[start-1]<0x80"),
                    dir == Dir::Backward || max == INFINITE,
                    "{dir:?}/{max}/{vectorized}: {src}",
                );
            }
        }
    }
}

#[test]
fn finite_ascii_scans_reject_the_first_unit_before_scanning() {
    for min in [0, 1, 2] {
        let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
        let cont = em.accept_ident();
        let _ = em.emit_vectorized_loop(
            ScanKind::Ranges {
                ranges: vec![(b'a', b'z')],
                complement: true,
            },
            min,
            50,
            LoopKind::Greedy,
            &cont,
        );
        let src: String = em.funcs.iter().map(ToString::to_string).collect();
        let src = src.replace(' ', "");
        let first = src
            .find("letbyte=bytes[pos]")
            .expect("test fixture must compile or produce the expected match");
        let scanner = src
            .find("letscan_budget=")
            .expect("test fixture must compile or produce the expected match");
        assert!(first < scanner);
        assert_eq!(src.contains("end-pos<"), min > 1);
    }
    let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
    let cont = em.accept_ident();
    let _ = em.emit_vectorized_loop(
        ScanKind::Ranges {
            ranges: Vec::new(),
            complement: true,
        },
        1,
        50,
        LoopKind::Greedy,
        &cont,
    );
    let src: String = em.funcs.iter().map(ToString::to_string).collect();
    assert!(!src.replace(' ', "").contains("letbyte=bytes[pos]"));
}

#[test]
fn finite_single_byte_scans_use_the_unit_test_without_a_scanner() {
    for bytes in [false, true] {
        let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
        em.bytes = bytes;
        let cont = em.accept_ident();
        let _ = em.emit_vectorized_loop(
            ScanKind::Ranges {
                ranges: vec![(b'a', b'z')],
                complement: true,
            },
            0,
            1,
            LoopKind::Greedy,
            &cont,
        );
        let src: String = em.funcs.iter().map(ToString::to_string).collect();
        let src = src.replace(' ', "");
        assert!(src.contains("pos<bytes.len()"));
        assert!(src.contains("bytes[pos]"));
        assert!(src.contains("pos+1"));
        assert!(!src.contains("scan_budget"));
        assert!(!src.contains("find_complement"));
    }
}

#[test]
fn bounded_general_loop_unrolls_max_minus_min_copies() {
    // `(ab){2,5}` unrolls `max - min` = 3 optional copies (each a fresh `opt_*`
    // fn); a `max - min`->`max + min` flip would unroll 7.
    let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
    let cont = em.accept_ident();
    em.emit_bounded_general_loop(
        &Node::Concatenate(vec![Node::One('a'), Node::One('b')]),
        2,
        5,
        LoopKind::Greedy,
        &cont,
    );
    let opt_copies = em
        .funcs
        .iter()
        .filter(|f| f.to_string().contains("fn opt_"))
        .count();
    assert_eq!(opt_copies, 3, "must unroll exactly max-min optional copies");
}

#[test]
fn atomic_general_loop_max_cap_tracks_finiteness() {
    // An atomic `(?>(ab)*)` (max INFINITE) emits no `count >= <max>` break; a
    // `max == INFINITE`->`!=` flip injects a spurious `>= u32::MAX` cap.
    let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
    let cont = em.accept_ident();
    let _ = em.emit_atomic_general_loop(
        &Node::Concatenate(vec![Node::One('a'), Node::One('b')]),
        0,
        INFINITE,
        &cont,
    );
    let src: String = em.funcs.iter().map(ToString::to_string).collect();
    assert!(
        !src.contains("4294967295"),
        "infinite atomic loop must not cap: {src}"
    );
    // A bounded atomic `(?>(ab){0,3})` DOES emit its `>= 3` break.
    let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
    let cont = em.accept_ident();
    let _ = em.emit_atomic_general_loop(
        &Node::Concatenate(vec![Node::One('a'), Node::One('b')]),
        0,
        3,
        &cont,
    );
    let src: String = em.funcs.iter().map(ToString::to_string).collect();
    assert!(
        src.contains(">= 3"),
        "bounded atomic loop must emit its max cap: {src}"
    );
}

#[test]
fn build_next_start_uses_exact_byte_candidates_for_an_ascii_case_pair_class() {
    let rt = quote! { ::regexity };
    // A one-character folded needle needs both cases, not a substring engine.
    for (first, second) in [('a', 'A'), ('A', 'a'), ('z', 'Z'), ('Z', 'z')] {
        let root = Node::Set(cc(false, vec![range(first, first), range(second, second)]));
        assert!(matches!(
            compute_start_opt(&root, false),
            StartOpt::Literals { literals, ci: true }
                if literals == [first.to_ascii_lowercase().to_string()]
        ));
        let scan = build_next_start(&Emitter::new(rt.clone(), Dir::Forward, 1), &root, &rt);
        let upper = proc_macro2::Literal::u8_unsuffixed(first.to_ascii_uppercase() as u8);
        let lower = proc_macro2::Literal::u8_unsuffixed(first.to_ascii_lowercase() as u8);
        assert_eq!(scan.strategy, SearchStrategy::Literals);
        assert_eq!(
            scan.required,
            RequiredFacts::analyze(&root, false, true).selected.fact()
        );
        assert!(scan.defs.is_empty());
        assert!(scan.prep.is_empty());
        assert_eq!(
            scan.body.to_string(),
            quote! { ::regexity::find_byte_set(bytes, start, &[#upper, #lower]) }.to_string()
        );
    }
}

#[test]
fn ascii_fold_scanner_keeps_non_ascii_simple_fold_candidates() {
    let rt = quote! { ::regexity };
    for (lower, upper, unicode, lead) in
        [('k', 'K', '\u{212a}', 0xe2), ('s', 'S', '\u{017f}', 0xc5)]
    {
        let root = Node::Set(cc(false, vec![range(lower, lower), range(upper, upper)]));
        let scan = build_next_start(&Emitter::new(rt.clone(), Dir::Forward, 1), &root, &rt);
        let upper_byte = proc_macro2::Literal::u8_unsuffixed(upper as u8);
        let lower_byte = proc_macro2::Literal::u8_unsuffixed(lower as u8);
        let lead = proc_macro2::Literal::u8_unsuffixed(lead);
        let upper = proc_macro2::Literal::character(upper);
        let lower = proc_macro2::Literal::character(lower);
        // Construct the expected literal from its code point, not a lookalike K.
        let unicode = proc_macro2::Literal::character(unicode);
        assert_eq!(scan.strategy, SearchStrategy::Literals);
        assert_eq!(
            scan.required,
            RequiredFacts::analyze(&root, false, true).selected.fact()
        );
        assert!(scan.defs.is_empty());
        assert!(scan.prep.is_empty());
        assert_eq!(
            scan.body.to_string(),
            quote! {
                let mut probe = start;
                loop {
                    let p = ::regexity::find_byte_set(bytes, probe, &[#upper_byte, #lower_byte, #lead])?;
                    let (ch, clen) = ::regexity::decode_char(bytes, p);
                    if matches!(ch, #upper | #lower | #unicode) {
                        return ::core::option::Option::Some(p);
                    }
                    probe = p + clen;
                }
            }.to_string(),
            "a shared UTF-8 lead is only a candidate; decode, verify, and advance a whole scalar"
        );
    }
}

#[test]
fn case_pair_scanner_byte_mode_excludes_unicode_fold_candidates() {
    let rt = quote! { ::regexity };
    for (lower, upper) in [('k', 'K'), ('s', 'S')] {
        let root = Node::Set(cc(false, vec![range(lower, lower), range(upper, upper)]));
        let mut em = Emitter::new(rt.clone(), Dir::Forward, 1);
        em.bytes = true;
        let scan = build_next_start(&em, &root, &rt);
        let upper = proc_macro2::Literal::u8_unsuffixed(upper as u8);
        let lower = proc_macro2::Literal::u8_unsuffixed(lower as u8);
        assert_eq!(scan.strategy, SearchStrategy::Literals);
        assert!(scan.defs.is_empty());
        assert!(scan.prep.is_empty());
        assert_eq!(
            scan.body.to_string(),
            quote! { ::regexity::find_byte_set(bytes, start, &[#upper, #lower]) }.to_string()
        );
    }
}

#[test]
fn case_pair_scanner_rejects_non_pairs_negation_and_set_operations() {
    use crate::char_class::SetOp;

    let rt = quote! { ::regexity };
    let mut difference = cc(false, vec![range('a', 'a'), range('A', 'A')]);
    difference
        .ops
        .push((SetOp::Difference, CharClass::single('a')));
    for class in [
        cc(true, vec![range('a', 'a'), range('A', 'A')]),
        cc(false, vec![range('a', 'z'), range('A', 'Z')]),
        cc(false, vec![range('a', 'a'), range('b', 'b')]),
        cc(false, vec![range('a', 'a'), range('a', 'a')]),
        cc(false, vec![range('1', '1'), range('2', '2')]),
        difference,
    ] {
        assert_eq!(set_as_case_pair(&class), None);
        let root = Node::Set(class);
        assert!(!matches!(
            compute_start_opt(&root, false),
            StartOpt::Literals { ci: true, .. }
        ));
        let scan = build_next_start(&Emitter::new(rt.clone(), Dir::Forward, 1), &root, &rt);
        assert_ne!(scan.strategy, SearchStrategy::Literals);
    }
}

#[test]
fn case_pair_scanner_preserves_multichar_folded_substring_guards() {
    let rt = quote! { ::regexity };
    for literal in ["ab", "sk"] {
        let root = Node::Concatenate(
            literal
                .chars()
                .map(|lower| {
                    let upper = lower.to_ascii_uppercase();
                    Node::Set(cc(false, vec![range(lower, lower), range(upper, upper)]))
                })
                .collect(),
        );
        let scan = build_next_start(&Emitter::new(rt.clone(), Dir::Forward, 1), &root, &rt);
        assert_eq!(scan.strategy, SearchStrategy::Literals);
        let defs = scan.defs.to_string();
        assert!(
            defs.contains("CiSubstring") && defs.contains("FoldedPrefilter"),
            "{defs}"
        );
        let body = scan.body.to_string().replace(' ', "");
        let prep = scan.prep.to_string().replace(' ', "");
        if literal.bytes().any(|b| matches!(b, b's' | b'k')) {
            assert!(prep.contains("contains_folded_ascii_lead(bytes,"), "{prep}");
            let mask = literal
                .bytes()
                .fold(0u128, |mask, byte| mask | (1u128 << byte));
            assert!(prep.contains(&format!("{mask}u128")), "{prep}");
            assert!(prep.contains("FoldedPrefilter::new"), "{prep}");
            assert!(prep.contains("OnceCell::new"), "{prep}");
            assert!(prep.contains("selected.get_or_init"), "{prep}");
        } else {
            assert!(!prep.contains("contains_folded_ascii_lead"), "{prep}");
            assert!(!prep.contains("OnceCell::new"), "{prep}");
            assert!(prep.contains("::core::option::Option::None"), "{prep}");
        }
        for forbidden in [
            "contains_folded_ascii_lead",
            "get_or_init",
            "OnceLock",
            "OnceCell",
        ] {
            assert!(!body.contains(forbidden), "{body}");
        }
        assert!(body.contains("(bytes)"), "{body}");
        assert!(body.contains(".find(bytes,start)"), "{body}");
        assert!(scan.prep.to_string().contains(literal));
    }
}

#[test]
fn case_pair_scanner_does_not_skip_nullable_or_anchored_starts() {
    let rt = quote! { ::regexity };
    let pair = cc(false, vec![range('a', 'a'), range('A', 'A')]);
    let nullable = Node::SingleLoop {
        unit: SingleUnit::Set(pair.clone()),
        min: 0,
        max: 1,
        kind: LoopKind::Greedy,
    };
    let scan = build_next_start(&Emitter::new(rt.clone(), Dir::Forward, 1), &nullable, &rt);
    assert_eq!(scan.strategy, SearchStrategy::None);
    assert_eq!(scan.required, RequiredFact::UNFILTERED);
    assert_eq!(
        scan.body.to_string(),
        quote! {
            if start <= bytes.len() {
                ::core::option::Option::Some(start)
            } else {
                ::core::option::Option::None
            }
        }
        .to_string()
    );
    let anchored = Node::Concatenate(vec![
        Node::Anchor(crate::ast::AnchorKind::Beginning),
        Node::Set(pair),
    ]);
    let scan = build_next_start(&Emitter::new(rt.clone(), Dir::Forward, 1), &anchored, &rt);
    assert_eq!(scan.strategy, SearchStrategy::AnchoredStart);
    assert_eq!(
        scan.body.to_string(),
        quote! {
            if start == 0 {
                ::core::option::Option::Some(0)
            } else {
                ::core::option::Option::None
            }
        }
        .to_string()
    );
}

#[test]
fn build_next_start_uses_a_folded_prefilter_for_a_non_ascii_case_fold() {
    let rt = quote! { ::regexity };
    let mut pair = CharClass::default();
    pair.items.push(ClassItem::Range('Ш', 'Ш'));
    pair.items.push(ClassItem::Range('ш', 'ш'));
    let scan = build_next_start(
        &Emitter::new(rt.clone(), Dir::Forward, 1),
        &Node::Set(pair),
        &rt,
    );
    let s = format!("{} {}", scan.prep, scan.body);
    assert!(s.contains("FoldedPrefilter"), "{s}");
    assert!(!s.contains("CiSubstring"), "{s}");
}

#[test]
fn byte_mode_does_not_utf8_encode_a_high_byte_first_set() {
    let rt = quote! { ::regexity };
    let mut class = CharClass::default();
    class.items.push(ClassItem::Range('\u{80}', '\u{80}'));
    let mut emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
    emitter.bytes = true;
    let scan = build_next_start(&emitter, &Node::Set(class), &rt);
    let s = format!("{} {} {}", scan.defs, scan.prep, scan.body);
    assert!(!s.contains("Prefilter"), "{s}");
    assert!(s.contains("RangeScanner"), "{s}");
}

#[test]
fn build_next_start_uses_a_multi_literal_prefilter_for_an_alternation() {
    let rt = quote! { ::regexity };
    // An alternation of literals scans with the multi-literal prefilter, and
    // both branches have to reach it or the scan would skip real matches.
    let scan = build_next_start(
        &Emitter::new(rt.clone(), Dir::Forward, 1),
        &Node::Alternate(vec![Node::One('a'), Node::One('b')]),
        &rt,
    );
    let s = format!("{} {}", scan.prep, scan.body);
    assert!(s.contains("Prefilter"), "{s}");
    assert!(!s.contains("FoldedPrefilter"), "{s}");
    assert!(s.contains("\"a\"") && s.contains("\"b\""), "{s}");
}

#[test]
fn end_anchored_reverse_candidate_is_lowered_directly_from_its_fact() {
    let rt = quote! { ::regexity };
    let mut letters = CharClass::default();
    letters.items.push(ClassItem::Range('a', 'z'));
    let root = Node::Concatenate(vec![
        Node::SingleLoop {
            unit: SingleUnit::Set(letters),
            min: 1,
            max: INFINITE,
            kind: LoopKind::Greedy,
        },
        Node::Multi("zq".into()),
        Node::Anchor(crate::ast::AnchorKind::End),
    ]);
    let facts = RequiredFacts::analyze(&root, false, true);
    let expected = facts.selected.fact();
    let mut em = Emitter::new(rt.clone(), Dir::Forward, 1);
    let scan = emit_next_start(&mut em, &root, &rt, true, &facts, None);
    assert_eq!(scan.strategy, SearchStrategy::ReverseAnchored);
    assert_eq!(scan.required, expected);
    let tokens = format!("{} {} {}", scan.defs, scan.prep, scan.body);
    assert!(tokens.contains("checked_sub"), "{tokens}");
    assert!(tokens.contains("literal_end"), "{tokens}");
    assert!(!tokens.contains("inner_finder . find"), "{tokens}");
}

/// `[a..=b]`-style items, as `ClassItem::Range`s.
fn ranges(pairs: &[(char, char)]) -> Vec<ClassItem> {
    pairs
        .iter()
        .map(|(lo, hi)| ClassItem::Range(*lo, *hi))
        .collect()
}

#[test]
fn items_test_groups_several_ranges_into_one_matches() {
    // Four or more ranges become a single `matches!`, which the compiler lowers
    // to a jump table or binary search, rather than a `||` chain of
    // `(lo..=hi).contains(&c)` calls it lowers to a sequential scan. The
    // `class/nonascii-32` icount case fell 6.9% on this and went flat in the
    // number of ranges.
    let em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
    let c = quote!(ch);
    let s = em
        .items_test(
            &ranges(&[
                ('\u{100}', '\u{200}'),
                ('\u{300}', '\u{400}'),
                ('\u{500}', '\u{600}'),
                ('\u{700}', '\u{800}'),
            ]),
            &c,
        )
        .to_string()
        .replace(' ', "");
    assert!(s.contains("matches!"), "{s}");
    assert!(
        !s.contains("contains"),
        "should be one `matches!`, not a chain: {s}"
    );
    assert_eq!(s.matches("matches!").count(), 1, "{s}");
    // Every range must survive the grouping: four arms, and no fewer.
    assert_eq!(s.matches("..=").count(), 4, "a range was dropped: {s}");
    assert_eq!(s.matches('|').count(), 3, "wrong number of arms: {s}");
}

#[test]
fn items_test_leaves_a_few_ranges_as_a_chain() {
    // Below the threshold the chain is already a couple of comparisons, and
    // wrapping it in a `matches!` only moves the codegen-size baseline. Three
    // ranges must stay a chain; the boundary is what an off-by-one would move.
    let em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
    let c = quote!(ch);
    let three = em
        .items_test(
            &ranges(&[
                ('\u{100}', '\u{200}'),
                ('\u{300}', '\u{400}'),
                ('\u{500}', '\u{600}'),
            ]),
            &c,
        )
        .to_string();
    assert!(three.contains("contains"), "{three}");
    assert!(!three.contains("matches !"), "{three}");
}

#[test]
fn items_test_keeps_builtins_beside_the_grouped_ranges() {
    // A class mixing ranges and a builtin must keep both: the ranges collapse
    // into one `matches!`, and the builtin stays a disjunct beside it. Dropping
    // either half would make the class match the wrong set.
    let em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
    let mut items = ranges(&[
        ('\u{100}', '\u{200}'),
        ('\u{300}', '\u{400}'),
        ('\u{500}', '\u{600}'),
        ('\u{700}', '\u{800}'),
    ]);
    items.push(ClassItem::Builtin(crate::char_class::Builtin::Digit));
    let s = em.items_test(&items, &quote!(ch)).to_string();
    assert!(s.contains("matches !"), "{s}");
    assert!(
        s.contains("is_digit"),
        "the builtin disjunct was dropped: {s}"
    );
    assert!(s.contains("||"), "{s}");
}

/// The three loop kinds take three different unbounded shapes.
///
/// `emit_general_loop` is the single place that decides: atomic goes to its own
/// emitter, and only greedy and lazy ever reach the star/iterative path. That
/// routing is load-bearing rather than cosmetic -- an atomic loop given the lazy
/// shape would offer its continuation a position it has already committed past,
/// and given the greedy shape would walk back into iterations it is supposed to
/// have frozen. Both compile, and both are silently wrong.
///
/// The shapes are told apart by what only each one emits: the greedy walk-back
/// decrements `p`, the lazy form tries the continuation before consuming and so
/// never does, and the atomic form is a different function entirely.
#[test]
fn an_unbounded_loop_is_routed_by_kind_to_its_own_shape() {
    let emit = |kind| {
        let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
        let cont = Ident::new("cont", Span::call_site());
        let name = em
            .emit_general_loop(&Node::One('a'), 1, INFINITE, kind, &cont)
            .to_string();
        let body: String = em.funcs.iter().map(ToString::to_string).collect();
        (name, body)
    };

    let (greedy, greedy_body) = emit(LoopKind::Greedy);
    assert!(greedy.starts_with("iloop"), "{greedy}");
    assert!(
        greedy_body.contains("p -= 1"),
        "greedy lost its walk-back: {greedy_body}"
    );

    let (lazy, lazy_body) = emit(LoopKind::Lazy);
    assert!(lazy.starts_with("iloop"), "{lazy}");
    assert!(
        !lazy_body.contains("p -= 1"),
        "lazy must not walk back: {lazy_body}"
    );

    let (atomic, atomic_body) = emit(LoopKind::Atomic);
    assert!(
        atomic.starts_with("aloop"),
        "an atomic loop must not be emitted as a star: {atomic}"
    );
    assert!(
        !atomic_body.contains("p -= 1"),
        "atomic must not walk back: {atomic_body}"
    );
}

#[test]
fn iterative_loops_memoize_intermediate_positions_only_when_sound() {
    let variable_width = Node::Set(cc(false, vec![range('a', 'a'), range('\u{e9}', '\u{e9}')]));
    for child in [Node::One('a'), variable_width] {
        for dir in [Dir::Forward, Dir::Backward] {
            for kind in [LoopKind::Greedy, LoopKind::Lazy] {
                for (max, loop_body, unsound) in [
                    (INFINITE, 0, false),
                    (4, 0, false),
                    (INFINITE, 1, false),
                    (INFINITE, 0, true),
                ] {
                    let mut em = Emitter::new(quote! { ::regexity }, dir, 1);
                    em.memo = true;
                    em.loop_body = loop_body;
                    em.memo_unsound_here = unsound;
                    let cont = Ident::new("cont", Span::call_site());
                    em.emit_general_loop(&child, 1, max, kind, &cont);
                    let body: String = em.funcs.iter().map(ToString::to_string).collect();
                    let intermediate = max == INFINITE && loop_body == 0 && !unsound;
                    let check = if kind == LoopKind::Greedy {
                        "caps . memo . failed (0 , np)"
                    } else {
                        "caps . memo . mark (0 , q)"
                    };
                    assert_eq!(body.contains(check), intermediate, "{body}");
                    assert_eq!(
                        body.contains("caps . memo . mark (0 , p)"),
                        intermediate && kind == LoopKind::Greedy,
                        "{body}"
                    );
                }
            }
        }
    }
}

#[test]
fn branching_loop_memoizes_first_answers_but_not_skipped_answers() {
    let child = Node::Concatenate(vec![
        Node::Loop {
            child: Box::new(Node::One('a')),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy,
        },
        Node::Alternate(vec![Node::One('b'), Node::Multi("bb".into())]),
    ]);
    for loop_body in [0, 1] {
        let mut em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
        em.memo = true;
        em.loop_body = loop_body;
        let cont = Ident::new("cont", Span::call_site());
        em.emit_general_loop(&child, 1, INFINITE, LoopKind::Greedy, &cont);
        let body: String = em.funcs.iter().map(ToString::to_string).collect();
        assert!(body.contains("fn floop"), "{body}");
        assert_eq!(body.contains("if nth == 0"), loop_body == 0, "{body}");
        let loops: Vec<_> = em
            .funcs
            .iter()
            .map(ToString::to_string)
            .filter(|body| body.contains("fn iloop"))
            .collect();
        assert_eq!(loops.len(), if loop_body == 0 { 2 } else { 1 }, "{body}");
        assert_eq!(
            loops[0].contains("caps . memo . failed"),
            loop_body == 0,
            "{body}"
        );
        assert!(
            !loops
                .last()
                .expect("test fixture must compile or produce the expected match")
                .contains("caps . memo . failed"),
            "{body}"
        );
    }
}

#[test]
fn atomic_loops_cache_only_capture_free_unbounded_tails() {
    let variable_width = Node::Set(cc(false, vec![range('a', 'a'), range('\u{e9}', '\u{e9}')]));
    let branching = Node::Alternate(vec![Node::One('a'), Node::Multi("aa".into())]);
    let captured = Node::Capture {
        child: Box::new(Node::One('a')),
        number: 1,
        name: None,
    };
    let nullable = Node::SingleLoop {
        unit: SingleUnit::One('a'),
        min: 0,
        max: 1,
        kind: LoopKind::Greedy,
    };
    for (child, eligible, fixed_width) in [
        (Node::One('a'), true, true),
        (Node::Multi("ab".into()), true, true),
        (variable_width, true, false),
        (branching, true, false),
        (captured, false, true),
        (nullable, false, false),
    ] {
        for dir in [Dir::Forward, Dir::Backward] {
            for min in [0, 2] {
                for (max, loop_body, unsound) in [
                    (INFINITE, 0, false),
                    (4, 0, false),
                    (INFINITE, 1, false),
                    (INFINITE, 0, true),
                ] {
                    let mut em = Emitter::new(quote! { ::regexity }, dir, 2);
                    em.memo = true;
                    em.loop_body = loop_body;
                    em.memo_unsound_here = unsound;
                    let cont = Ident::new("cont", Span::call_site());
                    em.emit_general_loop(&child, min, max, LoopKind::Atomic, &cont);
                    let body: String = em.funcs.iter().map(ToString::to_string).collect();
                    let cached = eligible && max == INFINITE && loop_body == 0 && !unsound;
                    assert_eq!(body.contains("let mandatory_end = p"), cached, "{body}");
                    assert_eq!(body.contains("let mut q = mandatory_end"), cached, "{body}");
                    assert_eq!(
                        body.contains("let run_start = p"),
                        cached && fixed_width,
                        "{body}"
                    );
                }
            }
        }
    }
}
