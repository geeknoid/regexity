//! Emitters for the two PCRE constructs that reach outside the node they sit
//! in: the subroutine call `(?2)` and the reported-start reset `\K`.

use crate::fast_hash::FastHashMap;

use proc_macro2::{Ident, Literal};
use quote::quote;

use crate::ast::Node;
use crate::emit::*;

/// The `Caps` slot `\K` writes its reported start into.
///
/// Slot 0 is group 0's, and group 0's span is the one `\K` edits. It is also
/// the only slot no other emitter touches: capture numbers start at 1 and every
/// bookkeeping slot is handed out from above the capture count, so the runtime
/// can read it as "the reported start, if a `\K` ran" with no further agreement
/// needed. See `helpers::search::reset_match_start`.
pub(in crate::emit) const MATCH_START_SLOT: usize = 0;

/// [`MATCH_START_SLOT`] as a capture *number*, for the save/restore lists that
/// are built from capture numbers rather than from slot indices. The two
/// coincide for the groups, which is the whole reason slot 0 is the right one.
pub(in crate::emit) const MATCH_START_SLOT_U32: u32 = MATCH_START_SLOT as u32;

/// Fallback depth limit for standalone emitter tests that do not install the
/// runtime trampoline.
///
/// Recursion depth here is driven by the *haystack* -- one level per nested
/// bracket in `\((?:[^()]|(?1))*\)` -- and each level costs a native stack frame
/// per emitted function in the called group's body. Without a ceiling a
/// deliberately nested input is a stack overflow, which is a crash rather than a
/// wrong answer, and a crash the caller cannot catch.
///
/// Production matchers suspend recursive calls onto the heap and do not use
/// this limit.
pub(in crate::emit) const MAX_SUBROUTINE_DEPTH: usize = 128;

impl Emitter {
    /// The entry point for capture group `index`, compiled on first use.
    ///
    /// Returns `None` when the pattern has no such group in the tree that is
    /// being emitted, which the parser has already rejected; the emitter answers
    /// with a never-matching node rather than assuming it cannot happen.
    fn subroutine_entry(&mut self, index: u32) -> Option<Ident> {
        if let Some(name) = self.subroutine_entries.get(&index) {
            return Some(name.clone());
        }
        let body = self.subroutine_bodies.get(&index)?.clone();
        // Reserve the name and the guard slot *before* compiling the body, so
        // that a call to `index` inside that body -- the recursive case, and the
        // whole point of the feature -- finds them already there.
        let name = self.fresh("subr");
        self.subroutine_entries.insert(index, name.clone());
        let slot = self.alloc_slot();
        self.subroutine_slots.insert(index, slot);

        // A called group is compiled against `accept`, not against whatever
        // continuation the first call site happened to have, so none of the
        // caller's loop-backtracking context applies to it.
        let candidates = self.loop_backtrack_candidates.take();
        let ranges = self.loop_backtrack_ranges.take();
        let forward = self.loop_backtrack_forward;
        let forward_literal = self.loop_forward_literal.take();
        self.loop_backtrack_forward = false;
        let accept = self.accept_ident();
        let inner = self.emit(&body, &accept);
        self.loop_backtrack_candidates = candidates;
        self.loop_backtrack_ranges = ranges;
        self.loop_backtrack_forward = forward;
        self.loop_forward_literal = forward_literal;

        let call_inner = self.tail_call(&inner, quote! { pos });
        self.push_named_fn(&name, true, call_inner);
        Some(name)
    }

    /// `(?N)` — run capture group `N`'s subexpression here.
    ///
    /// Three things make this a call rather than an inlined copy, and all three
    /// are PCRE2's rules rather than convenience:
    ///
    /// * It is **atomic**. Once the called group has matched, it is never
    ///   re-entered, so the call site does not offer the continuation a second
    ///   answer. This is what stops a recursive call from being an exponential
    ///   search, and it is what `grep -P` does.
    /// * Every capture slot the call wrote is **restored** when it returns.
    ///   `grep -P '(a(.)c)(?1)'` against `abcaXc` matches the whole subject and
    ///   still reports group 2 as `b`, not `X`.
    /// * A re-entry at the same position fails rather than recursing, because a
    ///   nullable group would otherwise spin forever. Productive recursive calls
    ///   push a typed frame onto the heap-backed trampoline before entering the
    ///   group.
    pub(in crate::emit) fn emit_subroutine_call(&mut self, index: u32, cont: &Ident) -> Ident {
        let Some(entry) = self.subroutine_entry(index) else {
            let none = self.ret_none();
            return self.push_fn(
                "nosubr",
                quote! {
                    let _ = (bytes, caps, pos);
                    #none
                },
            );
        };
        let slot = self.subroutine_slots[&index];
        let body = self.subroutine_bodies[&index].clone();
        if self.trampoline {
            let rt = self.rt.clone();
            let slots = self.capture_slot_literals(&body);
            return self.push_fn(
                "subcall",
                quote! {
                    const SLOTS: &[usize] = &[ #( #slots ),* ];
                    let guard = caps[#slot];
                    let depth = match guard {
                        ::core::option::Option::Some((at, depth)) => {
                            if at == pos {
                                return Step::Return(::core::option::Option::None);
                            }
                            depth + 1
                        }
                        ::core::option::Option::None => 1,
                    };
                    if depth > #rt::CPS_MAX_SUBROUTINE_DEPTH {
                        return Step::Return(::core::option::Option::None);
                    }
                    let save_base = save_slots(caps, &mut tr.saved_caps, SLOTS);
                    caps[#slot] = ::core::option::Option::Some((pos, depth));
                    tr.stack.push(Frame::SubReturn {
                        slot: #slot,
                        guard,
                        cont: #cont,
                        slots: SLOTS,
                        save_base,
                    });
                    Step::Call(#entry, pos)
                },
            );
        }
        let limit = Literal::usize_unsuffixed(MAX_SUBROUTINE_DEPTH);
        let (save, restore) = capture_save_restore(&body, self.capture_layout);
        self.push_fn(
            "subcall",
            quote! {
                let guard = caps[#slot];
                let depth = match guard {
                    ::core::option::Option::Some((at, depth)) => {
                        if at == pos {
                            return ::core::option::Option::None;
                        }
                        depth + 1
                    }
                    ::core::option::Option::None => 1,
                };
                if depth > #limit {
                    return ::core::option::Option::None;
                }
                #( #save )*
                caps[#slot] = ::core::option::Option::Some((pos, depth));
                let called = #entry(bytes, caps, pos);
                caps[#slot] = guard;
                #( #restore )*
                match called {
                    ::core::option::Option::Some(end) => #cont(bytes, caps, end),
                    ::core::option::Option::None => ::core::option::Option::None,
                }
            },
        )
    }

    /// `\K` — record this position as the reported start of the match.
    ///
    /// Zero width and never a failure of its own, but it does have to be undone:
    /// a `\K` in a branch that is later abandoned must not leave its position
    /// behind for a different branch's match to report. The rollback is the same
    /// shape `emit_capture` uses, and for the same reason.
    pub(in crate::emit) fn emit_match_start_reset(&mut self, cont: &Ident) -> Ident {
        let slot = self
            .capture_slot(MATCH_START_SLOT_U32)
            .expect("every matcher layout reserves the whole-match slot");
        let body = if self.trampoline {
            quote! {
                let prev = caps[#slot];
                caps[#slot] = ::core::option::Option::Some((pos, pos));
                tr.stack.push(Frame::RestoreSlotOnNone { slot: #slot, prev });
                Step::Call(#cont, pos)
            }
        } else {
            quote! {
                let prev = caps[#slot];
                caps[#slot] = ::core::option::Option::Some((pos, pos));
                let r = #cont(bytes, caps, pos);
                if r.is_none() {
                    caps[#slot] = prev;
                }
                r
            }
        };
        self.push_fn("kreset", body)
    }
}

/// Collect the body of every capture group a subroutine call names, keyed by
/// number.
///
/// Walks the whole tree rather than stopping at the first hit, because a call
/// may name a group defined after it (`(?4){5}` in the corpus's IPv6 pattern)
/// or a group it is itself inside. Only the groups that are actually called are
/// recorded: an uncalled group costs nothing here and a second copy of its
/// matcher functions if it were.
pub(in crate::emit) fn collect_subroutines(root: &Node) -> FastHashMap<u32, Node> {
    let mut wanted = Vec::new();
    called_indices(root, &mut wanted);
    wanted.sort_unstable();
    wanted.dedup();
    let mut out = FastHashMap::default();
    for index in wanted {
        if let Some(node) = find_capture(root, index) {
            out.insert(index, node.clone());
        }
    }
    out
}

fn called_indices(node: &Node, out: &mut Vec<u32>) {
    match node {
        Node::SubroutineCall { index } => out.push(*index),
        Node::Concatenate(v) | Node::Alternate(v) => {
            for n in v {
                called_indices(n, out);
            }
        }
        Node::Capture { child, .. }
        | Node::Atomic(child)
        | Node::Loop { child, .. }
        | Node::Lookaround { child, .. } => called_indices(child, out),
        Node::BackreferenceConditional { yes, no, .. } => {
            called_indices(yes, out);
            called_indices(no, out);
        }
        Node::ExpressionConditional { cond, yes, no } => {
            called_indices(cond, out);
            called_indices(yes, out);
            called_indices(no, out);
        }
        Node::Empty
        | Node::Nothing
        | Node::One(_)
        | Node::Notone(_)
        | Node::Set(_)
        | Node::Multi(_)
        | Node::SingleLoop { .. }
        | Node::Boundary(_)
        | Node::Anchor(_)
        | Node::MatchStartReset
        | Node::Backreference { .. } => {}
    }
}

fn find_capture(node: &Node, index: u32) -> Option<&Node> {
    match node {
        Node::Capture { number, child, .. } => {
            if *number == index {
                return Some(node);
            }
            find_capture(child, index)
        }
        Node::Concatenate(v) | Node::Alternate(v) => v.iter().find_map(|n| find_capture(n, index)),
        Node::Atomic(child) | Node::Loop { child, .. } | Node::Lookaround { child, .. } => {
            find_capture(child, index)
        }
        Node::BackreferenceConditional { yes, no, .. } => {
            find_capture(yes, index).or_else(|| find_capture(no, index))
        }
        Node::ExpressionConditional { cond, yes, no } => find_capture(cond, index)
            .or_else(|| find_capture(yes, index))
            .or_else(|| find_capture(no, index)),
        Node::Empty
        | Node::Nothing
        | Node::One(_)
        | Node::Notone(_)
        | Node::Set(_)
        | Node::Multi(_)
        | Node::SingleLoop { .. }
        | Node::Boundary(_)
        | Node::Anchor(_)
        | Node::MatchStartReset
        | Node::SubroutineCall { .. }
        | Node::Backreference { .. } => None,
    }
}

/// Whether `root` contains a `\K`.
pub(in crate::emit) fn has_match_start_reset(root: &Node) -> bool {
    match root {
        Node::MatchStartReset => true,
        Node::Concatenate(v) | Node::Alternate(v) => v.iter().any(has_match_start_reset),
        Node::Capture { child, .. }
        | Node::Atomic(child)
        | Node::Loop { child, .. }
        | Node::Lookaround { child, .. } => has_match_start_reset(child),
        Node::BackreferenceConditional { yes, no, .. } => {
            has_match_start_reset(yes) || has_match_start_reset(no)
        }
        Node::ExpressionConditional { cond, yes, no } => {
            has_match_start_reset(cond) || has_match_start_reset(yes) || has_match_start_reset(no)
        }
        Node::Empty
        | Node::Nothing
        | Node::One(_)
        | Node::Notone(_)
        | Node::Set(_)
        | Node::Multi(_)
        | Node::SingleLoop { .. }
        | Node::Boundary(_)
        | Node::Anchor(_)
        | Node::SubroutineCall { .. }
        | Node::Backreference { .. } => false,
    }
}
