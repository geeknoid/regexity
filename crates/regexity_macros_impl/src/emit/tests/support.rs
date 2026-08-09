//! Fixtures the emit tests share.

use proc_macro2::TokenStream;

use crate::ast::{LoopKind, Node, SingleUnit};
use crate::char_class::{Builtin, CharClass, ClassItem};
use crate::emit::EmitContext;

pub(super) fn cc(negated: bool, items: Vec<ClassItem>) -> CharClass {
    CharClass {
        negated,
        items,
        ops: Vec::new(),
    }
}

pub(super) fn range(lo: char, hi: char) -> ClassItem {
    ClassItem::Range(lo, hi)
}

/// A single-char ASCII class node `[c]`.
pub(super) fn set1(c: char) -> Node {
    Node::Set(cc(false, vec![range(c, c)]))
}

/// An [`EmitContext`] for the codegen-heuristic tests.
pub(super) fn set_ctx(name: &str, rtl: bool, capture_count: u32) -> EmitContext {
    EmitContext {
        capture_count,
        right_to_left: rtl,
        ..EmitContext::for_test(name, name)
    }
}

/// Emit `root` under `ctx` with the context's facts re-derived from `root`.
///
/// The one way these tests reach the emitter, because a fixture context built
/// by `set_ctx` analyzes `Node::Empty` and every production builder analyzes the
/// tree it emits. See [`EmitContext::rooted`] for what a stale context silently
/// costs: the emitter sees no pure literal set and an unfiltered candidate
/// stream, and declines the very strategies these tests assert on.
pub(super) fn emit_rooted(root: &Node, ctx: &EmitContext) -> TokenStream {
    crate::emit::emit_regex(root, &ctx.rooted(root))
}

/// `[lo-hi]{n}`, the shape the Shift-And packer is built for.
pub(super) fn run(lo: char, hi: char, n: u32) -> Node {
    class_run(cc(false, vec![range(lo, hi)]), n)
}

/// A class repeated `n` times, as `[...]{n}`.
pub(super) fn class_run(cc: CharClass, n: u32) -> Node {
    Node::SingleLoop {
        unit: SingleUnit::Set(cc),
        min: n,
        max: n,
        kind: LoopKind::Greedy,
    }
}

pub(super) fn unicode_digit() -> CharClass {
    cc(false, vec![ClassItem::Builtin(Builtin::Digit)])
}

pub(super) fn not_lowercase() -> CharClass {
    cc(true, vec![range('a', 'z')])
}
