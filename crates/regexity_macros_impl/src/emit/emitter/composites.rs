//! Emitters for the nodes built out of other nodes: concatenation,
//! alternation, capture, atomic groups and look-around.

use proc_macro2::{Ident, Literal};
use quote::quote;

use crate::ast::{Node, SingleUnit};
use crate::char_class::CharClass;
use crate::emit::*;
use crate::reduce::{contains_capture, node_chars_within, unit_to_class};

fn fixed_byte_width(node: &Node) -> Option<usize> {
    match node {
        Node::Empty | Node::Boundary(_) | Node::Anchor(_) | Node::Lookaround { .. } => Some(0),
        Node::One(_) | Node::Notone(_) | Node::Set(_) => Some(1),
        Node::Multi(s) => Some(s.chars().count()),
        Node::SingleLoop { min, max, .. } if min == max => Some(*min as usize),
        Node::Loop {
            child, min, max, ..
        } if min == max => fixed_byte_width(child)?.checked_mul(*min as usize),
        Node::Capture { child, .. } | Node::Atomic(child) => fixed_byte_width(child),
        Node::Concatenate(children) => children.iter().try_fold(0usize, |width, child| {
            width.checked_add(fixed_byte_width(child)?)
        }),
        Node::Alternate(branches) => {
            let width = fixed_byte_width(branches.first()?)?;
            branches
                .iter()
                .skip(1)
                .all(|branch| fixed_byte_width(branch) == Some(width))
                .then_some(width)
        }
        _ => None,
    }
}

fn fixed_offset_literal(children: &[Node]) -> Option<(usize, &[u8])> {
    let mut offset = 0usize;
    for child in children {
        if let Node::Multi(literal) = child
            && literal.len() >= 4
            && literal.is_ascii()
            && offset >= 4
        {
            return Some((offset, literal.as_bytes()));
        }
        offset = offset.checked_add(fixed_byte_width(child)?)?;
    }
    None
}

fn is_fixed_guard_atom(node: &Node) -> bool {
    matches!(node, Node::Set(_)) || matches!(node, Node::One(c) if c.is_ascii())
}

fn fixed_offset_atom_run(children: &[Node]) -> Option<(usize, &[Node])> {
    let mut offset = 0usize;
    for (index, child) in children.iter().enumerate() {
        if offset >= 4 && is_fixed_guard_atom(child) {
            let len = children[index..]
                .iter()
                .take_while(|node| is_fixed_guard_atom(node))
                .count();
            if len >= 4 {
                return Some((offset, &children[index..index + len]));
            }
        }
        offset = offset.checked_add(fixed_byte_width(child)?)?;
    }
    None
}

/// Whether every successful suffix match reaches the same end as `unit*`.
///
/// With no captures, which candidate produced that span is unobservable, so a
/// greedy loop may try sparse candidates from the front instead of scanning the
/// whole run backward. This recognizes a suffix ending in the same unbounded
/// atomic scan; anchors and boundaries after it inspect the shared endpoint.
fn suffix_reaches_same_scan_end(suffix: &[Node], unit: &SingleUnit) -> bool {
    if suffix.iter().any(contains_capture) {
        return false;
    }
    let Some((tail_index, tail)) = suffix
        .iter()
        .enumerate()
        .rev()
        .find(|(_, node)| !matches!(node, Node::Anchor(_) | Node::Boundary(_)))
    else {
        return false;
    };
    if !matches!(
        tail,
        Node::SingleLoop {
            unit: tail_unit,
            min: 0,
            max: crate::ast::INFINITE,
            kind: crate::ast::LoopKind::Atomic,
        } if tail_unit == unit
    ) {
        return false;
    }
    let content = unit_to_class(unit);
    suffix[..tail_index]
        .iter()
        .all(|node| node_chars_within(node, &content))
}

fn optional_suffix_line_end_triggers(suffix: &[Node]) -> Option<Vec<u8>> {
    let [optional @ .., Node::Anchor(crate::ast::AnchorKind::Eol)] = suffix else {
        return None;
    };
    if optional.is_empty() {
        return None;
    }
    let mut triggers = Vec::new();
    for node in optional {
        let Node::Loop {
            child,
            min: 0,
            max: 1,
            ..
        } = node
        else {
            return None;
        };
        triggers.push(required_ascii_bytes(child).into_iter().next()?);
    }
    triggers.sort_unstable();
    triggers.dedup();
    Some(triggers)
}

fn wrapped_single_loop(node: &Node) -> Option<(&SingleUnit, u32, u32)> {
    match node {
        Node::SingleLoop { unit, min, max, .. } => Some((unit, *min, *max)),
        Node::Capture { child, .. } | Node::Atomic(child) => wrapped_single_loop(child),
        _ => None,
    }
}

impl Emitter {
    pub(in crate::emit) fn emit_concat(&mut self, children: &[Node], cont: &Ident) -> Ident {
        let mut next = cont.clone();
        match self.dir {
            Dir::Forward => {
                for (i, child) in children.iter().enumerate().rev() {
                    let outer = self.loop_backtrack_candidates.take();
                    let outer_ranges = self.loop_backtrack_ranges.take();
                    let outer_forward = self.loop_backtrack_forward;
                    let outer_lazy_triggers = self.lazy_line_end_triggers.take();
                    self.loop_backtrack_forward = false;
                    self.lazy_line_end_triggers = None;
                    let is_single_loop = wrapped_single_loop(child).is_some();
                    self.loop_backtrack_candidates = is_single_loop
                        .then(|| branch_first_bytes(&Node::Concatenate(children[i + 1..].to_vec())))
                        .flatten();
                    self.loop_backtrack_ranges = (self.loop_backtrack_candidates.is_none()
                        && is_single_loop)
                        .then(|| match &children[i + 1..] {
                            [Node::Set(class), ..] => class_run_ranges(class),
                            _ => None,
                        })
                        .flatten();
                    if let Some((unit, min, max)) = wrapped_single_loop(child) {
                        self.loop_backtrack_forward = min == 0
                            && max == crate::ast::INFINITE
                            && suffix_reaches_same_scan_end(&children[i + 1..], unit);
                        self.lazy_line_end_triggers = (min > 0
                            && max == crate::ast::INFINITE
                            && matches!(unit, SingleUnit::Set(class) if class_is_universal(class)))
                        .then(|| optional_suffix_line_end_triggers(&children[i + 1..]))
                        .flatten();
                    }
                    next = self.emit(child, &next);
                    self.loop_backtrack_candidates = outer;
                    self.loop_backtrack_ranges = outer_ranges;
                    self.loop_backtrack_forward = outer_forward;
                    self.lazy_line_end_triggers = outer_lazy_triggers;
                }
            }

            Dir::Backward => {
                for child in children {
                    next = self.emit(child, &next);
                }
            }
        }
        if self.bytes
            && self.dir == Dir::Forward
            && let Some((offset, literal)) = fixed_offset_literal(children)
        {
            let target = next;
            let literal = Literal::byte_string(literal);
            next = self.push_fn(
                "guard",
                quote! {
                    if pos
                        .checked_add(#offset)
                        .is_some_and(|at| bytes.get(at..).is_some_and(|rest| rest.starts_with(#literal)))
                    {
                        #target(bytes, caps, pos)
                    } else {
                        ::core::option::Option::None
                    }
                },
            );
        } else if self.bytes
            && self.dir == Dir::Forward
            && let Some((offset, atoms)) = fixed_offset_atom_run(children)
        {
            let target = next;
            let len = atoms.len();
            let tests = atoms.iter().enumerate().map(|(index, atom)| {
                let at = quote! { at + #index };
                match atom {
                    Node::One(c) => {
                        let byte = Literal::u8_unsuffixed(*c as u8);
                        quote! { bytes[#at] == #byte }
                    }
                    Node::Set(class) => {
                        let ch = quote! { bytes[#at] as char };
                        self.class_test(class, &ch)
                    }
                    _ => unreachable!(),
                }
            });
            next = self.push_fn(
                "guard",
                quote! {
                    if pos
                        .checked_add(#offset)
                        .is_some_and(|at| at + #len <= bytes.len() && #( (#tests) )&&*)
                    {
                        #target(bytes, caps, pos)
                    } else {
                        ::core::option::Option::None
                    }
                },
            );
        }
        next
    }

    pub(in crate::emit) fn emit_alternate(&mut self, branches: &[Node], cont: &Ident) -> Ident {
        if let Some(id) = self.try_emit_switch(branches, cont) {
            return id;
        }
        // The switch path proved the branches are told apart by their first byte,
        // so at most one of them can run at a position and nothing is re-entered.
        // Reaching here means no such proof, which is exactly the shape that
        // re-explores a shared suffix once per way of spelling the prefix.
        let cont = &self.memo_point(cont);
        let branch_fns: Vec<Ident> = branches.iter().map(|b| self.emit(b, cont)).collect();
        let calls = branch_fns.iter().map(|f| {
            quote! {
                if let ::core::option::Option::Some(end) = #f(bytes, caps, pos) {
                    return ::core::option::Option::Some(end);
                }
            }
        });
        self.push_fn(
            "alt",
            quote! {
                #( #calls )*
                ::core::option::Option::None
            },
        )
    }

    fn shared_run_prefix_guard(&self, branches: &[&Node]) -> Option<proc_macro2::TokenStream> {
        fn marker(node: &Node) -> Option<u8> {
            match node {
                Node::One(c) if c.is_ascii() => Some(*c as u8),
                Node::Multi(text) => text.as_bytes().first().copied().filter(u8::is_ascii),
                _ => None,
            }
        }

        if branches.len() < 2 {
            return None;
        }
        let Node::Concatenate(children) = branches.first()? else {
            return None;
        };
        let prefix = children.first()?;
        let Node::SingleLoop { unit, min, max, .. } = prefix else {
            return None;
        };
        // Bound the extra work to one vector's worth of ASCII units. Prefix
        // wrappers are deliberately not peeled: the guard publishes no state.
        if *min == 0 || min > max || *max > 32 {
            return None;
        }
        let marker_byte = marker(children.get(1)?)?;
        let class = unit_to_class(unit);
        if !class_ascii_membership_exact(&class)
            || !class_matches_no_non_ascii(&class)
            || class.contains(char::from(marker_byte))
        {
            return None;
        }
        if !branches.iter().all(|branch| {
            matches!(branch, Node::Concatenate(children)
                if children.first() == Some(prefix)
                    && children.get(1).and_then(marker) == Some(marker_byte))
        }) {
            return None;
        }
        let min = Literal::usize_unsuffixed(*min as usize);
        let max = Literal::usize_unsuffixed(*max as usize);
        let marker_byte = Literal::u8_unsuffixed(marker_byte);
        let test = self.unit_test(unit, &quote! { ch });
        // A marker outside the run's class has only one possible endpoint,
        // regardless of greediness. Reject the whole group on a prefix miss;
        // successful prefixes still enter every original branch in order.
        Some(quote! {
            let prefix_limit = bytes.len().min(pos.saturating_add(#max));
            let mut prefix_end = pos;
            while prefix_end < prefix_limit {
                let ch = bytes[prefix_end] as char;
                if !(#test) {
                    break;
                }
                prefix_end += 1;
            }
            if prefix_end - pos < #min
                || bytes.get(prefix_end) != ::core::option::Option::Some(&#marker_byte)
            {
                return ::core::option::Option::None;
            }
        })
    }

    /// When forward branches have useful ASCII start sets, dispatch with a `match`.
    ///
    /// Branches sharing a first byte are grouped rather than rejected: the
    /// `match` selects the group, then the group's branches are tried in their
    /// original order. Order *within* a group is what leftmost-first and
    /// capture selection depend on; order *across* groups cannot matter, since
    /// each group demands a different byte at `pos` and at most one can run.
    pub(in crate::emit) fn try_emit_switch(
        &mut self,
        branches: &[Node],
        cont: &Ident,
    ) -> Option<Ident> {
        if self.dir != Dir::Forward || branches.len() < 2 {
            return None;
        }
        // Bucket the branches by the byte they can start with, so that a
        // position only tries the branches that byte can begin.
        //
        // A branch whose first byte cannot be pinned down does not destroy the
        // switch; it simply joins every bucket. That distinction is the whole
        // value of this on a wide alternation: the 990-branch date regex in
        // rebar's `03-date` has branches opening `[0-3]` and, under `(?i)`,
        // `[Jj]`, and *one* such branch used to make the emitter give up and
        // try all 990 at every position.
        //
        // Soundness rests on one asymmetry. A branch whose first byte is known
        // to lie in `S` cannot match where the haystack byte is outside `S`, so
        // leaving it out of those buckets removes only attempts that must fail.
        // A branch whose first byte is *not* known might match anywhere, so it
        // is left in everywhere. Alternation is ordered, and each bucket keeps
        // its branches in the original relative order, so leftmost-first is
        // preserved exactly.
        let mut keys: Vec<u8> = Vec::new();
        let mut seen = [false; 256];
        let classified: Vec<(usize, Option<BranchFirstBytes>)> = branches
            .iter()
            .enumerate()
            .map(|(i, b)| {
                let fb = classify_branch_first_bytes(b);
                if let Some(class) = &fb {
                    for &c in &class.ascii {
                        if !seen[c as usize] {
                            seen[c as usize] = true;
                            keys.push(c);
                        }
                    }
                }
                (i, fb)
            })
            .collect();

        if keys.len() < 2 {
            // Nothing to switch on: one key (or none) means the `match` decides
            // nothing and only adds a byte test the branches repeat anyway.
            return None;
        }
        // Branches that could start with anything. They are tried in every arm,
        // so they are the term that can make this cost more than it saves.
        let unknown: Vec<usize> = classified
            .iter()
            .filter(|(_, fb)| fb.is_none())
            .map(|(i, _)| *i)
            .collect();
        if unknown.len() * keys.len() > MAX_SWITCH_ARM_ENTRIES {
            // Duplicating the unclassifiable branches across every arm would
            // cost more code than the dispatch saves.
            return None;
        }

        let mut groups: Vec<(u8, Vec<&Node>)> = Vec::with_capacity(keys.len());
        for &k in &keys {
            let mut group = Vec::new();
            for (i, fb) in &classified {
                let takes = match fb {
                    Some(class) => class.ascii.contains(&k),
                    None => true,
                };
                if takes {
                    group.push(&branches[*i]);
                }
            }
            groups.push((k, group));
        }
        // Truly unclassifiable branches are tried for every otherwise-unhandled
        // ASCII byte and at end of input. Branches that can start non-ASCII join
        // the high-byte arm without being duplicated across unrelated ASCII arms.
        let fallback: Vec<&Node> = unknown.iter().map(|&i| &branches[i]).collect();
        let high_fallback: Vec<&Node> = classified
            .iter()
            .filter(|(_, fb)| fb.as_ref().is_none_or(|class| class.high))
            .map(|(i, _)| &branches[*i])
            .collect();

        // A group holding several branches re-explores whatever follows the
        // alternation once per branch, which is the shape the memo point exists
        // to cut. A switch that groups nothing keeps the original guarantee that
        // at most one branch runs, and so stays memo-free.
        let grouped = groups.iter().any(|(_, bs)| bs.len() > 1);
        let cont = &if grouped {
            self.memo_point(cont)
        } else {
            cont.clone()
        };

        // Emit each branch exactly once and let the arms share the identifier.
        // A branch that lands in twenty buckets must not be twenty copies of
        // itself.
        let mut emitted: Vec<Option<Ident>> = vec![None; branches.len()];
        let mut fn_for = |em: &mut Self, node: &Node, cont: &Ident| -> Ident {
            let idx = branches
                .iter()
                .position(|b| std::ptr::eq(b, node))
                .expect("group members are borrowed from `branches`");
            if let Some(id) = &emitted[idx] {
                return id.clone();
            }
            let id = em.emit(node, cont);
            emitted[idx] = Some(id.clone());
            id
        };

        let call_list = |fns: &[Ident]| {
            let calls = fns.iter().map(|f| {
                quote! {
                    if let ::core::option::Option::Some(end) = #f(bytes, caps, pos) {
                        return ::core::option::Option::Some(end);
                    }
                }
            });
            quote! {
                #( #calls )*
                ::core::option::Option::None
            }
        };

        fn second_byte_dispatch(
            fns: &[Ident],
            prefixes: &[Vec<Vec<u8>>],
        ) -> Option<proc_macro2::TokenStream> {
            let mut keys = Vec::new();
            for prefix in prefixes.iter().filter(|prefix| prefix.len() > 1) {
                for &byte in &prefix[1] {
                    if !keys.contains(&byte) {
                        keys.push(byte);
                    }
                }
            }
            let unknown: Vec<usize> = prefixes
                .iter()
                .enumerate()
                .filter(|(_, prefix)| prefix.len() <= 1)
                .map(|(index, _)| index)
                .collect();
            if keys.len() < 2 || unknown.len() * keys.len() > MAX_SWITCH_ARM_ENTRIES {
                return None;
            }

            let calls = |functions: &[Ident]| {
                let attempts = functions.iter().map(|function| {
                    quote! {
                        if let ::core::option::Option::Some(end) =
                            #function(bytes, caps, pos)
                        {
                            return ::core::option::Option::Some(end);
                        }
                    }
                });
                quote! {
                    #( #attempts )*
                    ::core::option::Option::None
                }
            };

            let mut arms = Vec::with_capacity(keys.len());
            for byte in keys {
                let byte_lit = Literal::u8_unsuffixed(byte);
                let selected: Vec<usize> = prefixes
                    .iter()
                    .enumerate()
                    .filter(|(_, prefix)| prefix.get(1).is_none_or(|values| values.contains(&byte)))
                    .map(|(index, _)| index)
                    .collect();
                let selected_fns: Vec<Ident> =
                    selected.iter().map(|&index| fns[index].clone()).collect();
                let body = calls(&selected_fns);
                arms.push(quote! {
                    #byte_lit => { #body }
                });
            }
            let unknown_fns: Vec<Ident> = unknown.iter().map(|&index| fns[index].clone()).collect();
            let fallback = calls(&unknown_fns);
            // ASCII fold hints do not exclude multibyte scalars at this offset.
            let high_fallback = calls(fns);
            Some(quote! {
                if pos + 1 < bytes.len() {
                    match bytes[pos + 1] {
                        #( #arms )*
                        0x80..=0xFF => { #high_fallback }
                        _ => { #fallback }
                    }
                } else {
                    #fallback
                }
            })
        }

        let mut arms = Vec::with_capacity(groups.len());
        for (c, group) in &groups {
            let lit = Literal::u8_unsuffixed(*c);
            let fns: Vec<Ident> = group.iter().map(|b| fn_for(self, b, cont)).collect();
            if let [f] = fns.as_slice() {
                arms.push(quote! {
                    #lit => #f(bytes, caps, pos),
                });
            } else {
                let prefixes: Vec<Vec<Vec<u8>>> = group
                    .iter()
                    .map(|branch| branch_prefix_bytes(branch))
                    .collect();
                let body = second_byte_dispatch(&fns, &prefixes).unwrap_or_else(|| call_list(&fns));
                let prefix_guard = self.shared_run_prefix_guard(group);
                arms.push(quote! {
                    #lit => { #prefix_guard #body }
                });
            }
        }

        // The unclassifiable branches, for the two ways the switch can fall
        // through. The end-of-haystack case is not decoration: a branch that
        // can match the empty string succeeds at `pos == bytes.len()`, where
        // every branch with a known first byte necessarily fails. The old
        // switch could return `None` there only because it demanded that every
        // branch have one.
        let fallback_fns: Vec<Ident> = fallback.iter().map(|b| fn_for(self, b, cont)).collect();
        let high_fallback_fns: Vec<Ident> = high_fallback
            .iter()
            .map(|b| fn_for(self, b, cont))
            .collect();
        let fallback_body = call_list(&fallback_fns);
        let high_fallback_body = call_list(&high_fallback_fns);
        let at_end_body = call_list(&fallback_fns);

        self.alternation_switches += 1;
        Some(self.push_fn(
            "altsw",
            quote! {
                if pos < bytes.len() {
                    match bytes[pos] {
                        #( #arms )*
                        0x80..=0xFF => { #high_fallback_body }
                        _ => { #fallback_body }
                    }
                } else {
                    #at_end_body
                }
            },
        ))
    }

    pub(in crate::emit) fn emit_capture(
        &mut self,
        number: u32,
        child: &Node,
        cont: &Ident,
    ) -> Ident {
        let n = self
            .capture_slot(number)
            .expect("parsed capture groups have an allocated operation slot");
        if !self.trampoline
            && matches!(
                child,
                Node::Empty
                    | Node::One(_)
                    | Node::Notone(_)
                    | Node::Set(_)
                    | Node::Multi(_)
                    | Node::Anchor(_)
                    | Node::Boundary(_)
            )
        {
            // These leaves neither observe captures nor offer another endpoint.
            // Match first so a failed leaf never publishes an opening capture.
            let accept = self.accept_ident();
            let child_fn = self.emit(child, &accept);
            return self.push_fn(
                "capopen",
                quote! {
                    let end = #child_fn(bytes, caps, pos)?;
                    let prev = caps[#n];
                    caps[#n] = ::core::option::Option::Some((pos, end));
                    let r = #cont(bytes, caps, end);
                    if r.is_none() {
                        caps[#n] = prev;
                    }
                    r
                },
            );
        }
        // Keep an in-progress span separate from the last completed capture.
        // Recursive calls save this opening position just like nested captures.
        let start_slot = if self.completed_capture_conditionals {
            self.alloc_slot()
        } else {
            n
        };
        let close = self.push_fn(
            "capclose",
            quote! {
                let prev = caps[#n];
                let start = match caps[#start_slot] { ::core::option::Option::Some((s, _)) => s, _ => pos };
                caps[#n] = ::core::option::Option::Some((start, pos));
                let r = #cont(bytes, caps, pos);
                if r.is_none() {
                    caps[#n] = prev;
                }
                r
            },
        );
        let child_then_close = self.emit(child, &close);
        let save_start = self.completed_capture_conditionals.then(|| {
            quote! {
                let prev_start = caps[#start_slot];
            }
        });
        let restore_start = self.completed_capture_conditionals.then(|| {
            quote! { caps[#start_slot] = prev_start; }
        });
        self.push_fn(
            "capopen",
            quote! {
                let prev = caps[#n];
                #save_start
                caps[#start_slot] = ::core::option::Option::Some((pos, pos));
                let r = #child_then_close(bytes, caps, pos);
                #restore_start
                if r.is_none() {
                    caps[#n] = prev;
                }
                r
            },
        )
    }

    pub(in crate::emit) fn emit_atomic(&mut self, child: &Node, cont: &Ident) -> Ident {
        let accept = self.accept_ident();
        let child_fn = self.emit(child, &accept);

        // An atomic group truncates the continuation chain the same way an
        // assertion does: inside it, a group's continuation is `accept`, which
        // always succeeds, so `emit_capture`'s own rollback never fires. The
        // restore therefore has to happen here, at the group boundary, or a
        // capture made inside a group whose enclosing branch later fails stays
        // visible. See `Node::capture_numbers`.
        let (save, restore) = capture_save_restore(child, self.capture_layout);

        self.push_fn(
            "atomic",
            quote! {
                #( #save )*
                match #child_fn(bytes, caps, pos) {
                    ::core::option::Option::Some(end) => {
                        let r = #cont(bytes, caps, end);
                        if r.is_none() {
                            #( #restore )*
                        }
                        r
                    }
                    ::core::option::Option::None => {
                        #( #restore )*
                        ::core::option::Option::None
                    }
                }
            },
        )
    }

    pub(in crate::emit) fn emit_lookaround(
        &mut self,
        negative: bool,
        behind: bool,
        child: &Node,
        cont: &Ident,
    ) -> Ident {
        let sub_dir = if behind { Dir::Backward } else { Dir::Forward };
        let prev_dir = self.dir;
        self.dir = sub_dir;
        let accept = self.accept_ident();
        let child_fn = self.emit(child, &accept);
        self.dir = prev_dir;

        // Captures made inside the assertion survive a *successful* lookaround
        // (Perl, PCRE and Python all report them), but they must be rolled back
        // if the enclosing branch later fails, and a negative lookaround must
        // never expose them at all. `emit_capture` restores a group only when
        // *its own* continuation fails, and inside an assertion that
        // continuation is `accept`, which always succeeds — so the rollback has
        // to happen here, at the assertion boundary.
        let (save, restore) = capture_save_restore(child, self.capture_layout);

        let body = if negative {
            quote! {
                #( #save )*
                match #child_fn(bytes, caps, pos) {
                    ::core::option::Option::Some(_) => {
                        #( #restore )*
                        ::core::option::Option::None
                    }
                    ::core::option::Option::None => {
                        #( #restore )*
                        #cont(bytes, caps, pos)
                    }
                }
            }
        } else {
            quote! {
                #( #save )*
                match #child_fn(bytes, caps, pos) {
                    ::core::option::Option::Some(_) => {
                        let r = #cont(bytes, caps, pos);
                        if r.is_none() {
                            #( #restore )*
                        }
                        r
                    }
                    ::core::option::Option::None => {
                        #( #restore )*
                        ::core::option::Option::None
                    }
                }
            }
        };
        self.push_fn("look", body)
    }
}

/// The most branches that may be duplicated across the arms of a first-byte
/// switch.
///
/// A branch whose first byte cannot be pinned down has to appear in every arm,
/// so the emitted code grows by the number of such branches times the number of
/// arms. The dispatch is only worth having while that product stays small
/// beside the alternation it is narrowing.
const MAX_SWITCH_ARM_ENTRIES: usize = 256;

/// The largest ASCII first-byte set a branch may have and still be classified.
///
/// Sixty-four covers token-like classes such as `[A-Za-z0-9_-]` while still
/// refusing near-universal classes such as `.`, which would fill almost every
/// arm without narrowing the dispatch.
const MAX_BRANCH_FIRST_BYTES: usize = 64;

struct BranchFirstBytes {
    ascii: Vec<u8>,
    high: bool,
}

/// The ASCII bytes an alternation branch can begin with, if that set is small
/// and certain.
///
/// `None` means "could begin with anything", which is always a safe answer: an
/// unclassified branch is tried in every arm, so a wrong `Some` loses matches
/// where a missing `Some` only loses speed. Everything here is therefore
/// deliberately conservative.
///
/// The node must also be unable to match the empty string. A nullable branch
/// succeeds without consuming, so no byte test can rule it out and it does not
/// belong to any single arm.
pub(in crate::emit) fn branch_first_bytes(node: &Node) -> Option<Vec<u8>> {
    let class = classify_branch_first_bytes(node)?;
    (!class.high).then_some(class.ascii)
}

fn classify_branch_first_bytes(node: &Node) -> Option<BranchFirstBytes> {
    if node_nullable(node) {
        return None;
    }
    first_bytes_of(node)
}

fn branch_prefix_bytes(node: &Node) -> Vec<Vec<u8>> {
    branch_prefix_bytes_with_folding(node, true)
}

pub(in crate::emit) fn branch_literal_prefix_bytes(node: &Node) -> Option<Vec<u8>> {
    let bytes: Vec<u8> = branch_prefix_bytes_with_folding(node, false)
        .into_iter()
        .flatten()
        .collect();
    (!bytes.is_empty()).then_some(bytes)
}

fn branch_prefix_bytes_with_folding(node: &Node, folding: bool) -> Vec<Vec<u8>> {
    fn prefix(node: &Node, out: &mut Vec<Vec<u8>>, folding: bool) -> bool {
        if out.len() >= 2 {
            return false;
        }
        match node {
            Node::One(c) if c.is_ascii() => out.push(vec![*c as u8]),
            Node::Multi(s) => {
                for c in s.chars() {
                    if !c.is_ascii() {
                        return false;
                    }
                    out.push(vec![c as u8]);
                    if out.len() >= 2 {
                        return false;
                    }
                }
            }
            Node::Set(cc) if folding => {
                let Some(c) = set_as_case_fold(cc) else {
                    return false;
                };
                if !c.is_ascii() {
                    return false;
                }
                let lower = c.to_ascii_lowercase() as u8;
                let upper = c.to_ascii_uppercase() as u8;
                if lower == upper {
                    out.push(vec![lower]);
                } else {
                    out.push(vec![lower, upper]);
                }
            }
            Node::Boundary(_) | Node::Anchor(_) | Node::Empty => {}
            Node::Capture { child, .. } | Node::Atomic(child) => {
                if !prefix(child, out, folding) {
                    return false;
                }
            }
            Node::Concatenate(children) => {
                for child in children {
                    if !prefix(child, out, folding) {
                        return false;
                    }
                }
            }
            _ => return false,
        }
        true
    }

    let mut bytes = Vec::with_capacity(2);
    prefix(node, &mut bytes, folding);
    bytes
}

/// The consuming half of [`branch_first_bytes`], applied once nullability has
/// been ruled out.
fn first_bytes_of(node: &Node) -> Option<BranchFirstBytes> {
    match node {
        Node::One(c) => Some(BranchFirstBytes {
            ascii: c.is_ascii().then_some(*c as u8).into_iter().collect(),
            high: !c.is_ascii(),
        }),
        Node::Multi(s) => {
            let c = s.chars().next()?;
            Some(BranchFirstBytes {
                ascii: c.is_ascii().then_some(c as u8).into_iter().collect(),
                high: !c.is_ascii(),
            })
        }
        Node::Set(cc) => set_first_bytes(cc),
        Node::Capture { child, .. } | Node::Atomic(child) => first_bytes_of(child),
        Node::SingleLoop { unit, .. } => match unit {
            SingleUnit::One(c) => Some(BranchFirstBytes {
                ascii: c.is_ascii().then_some(*c as u8).into_iter().collect(),
                high: !c.is_ascii(),
            }),
            SingleUnit::Set(cc) => set_first_bytes(cc),
            SingleUnit::Notone(_) => None,
        },
        Node::Loop { child, .. } => first_bytes_of(child),
        Node::Concatenate(v) => {
            let mut out = BranchFirstBytes {
                ascii: Vec::new(),
                high: false,
            };
            for node in v {
                if matches!(node, Node::Boundary(_) | Node::Anchor(_)) {
                    continue;
                }
                let part = first_bytes_of(node)?;
                out.high |= part.high;
                for byte in part.ascii {
                    if !out.ascii.contains(&byte) {
                        out.ascii.push(byte);
                    }
                }
                if out.ascii.len() > MAX_BRANCH_FIRST_BYTES {
                    return None;
                }
                if !node_nullable(node) {
                    return Some(out);
                }
            }
            (!out.ascii.is_empty() || out.high).then_some(out)
        }
        // An alternation of alternations: the branch can begin with any byte any
        // of its own branches can.
        Node::Alternate(v) => {
            let mut out = BranchFirstBytes {
                ascii: Vec::new(),
                high: false,
            };
            for b in v {
                if node_nullable(b) {
                    return None;
                }
                let branch = first_bytes_of(b)?;
                out.high |= branch.high;
                for c in branch.ascii {
                    if !out.ascii.contains(&c) {
                        out.ascii.push(c);
                    }
                }
                if out.ascii.len() > MAX_BRANCH_FIRST_BYTES {
                    return None;
                }
            }
            (!out.ascii.is_empty() || out.high).then_some(out)
        }
        _ => None,
    }
}

/// The ASCII bytes a character class can match, plus whether it can begin with
/// a non-ASCII character.
///
/// The two parts stay separate so Unicode case-fold classes can use precise
/// ASCII buckets while remaining reachable through the high-byte fallback.
fn set_first_bytes(cc: &CharClass) -> Option<BranchFirstBytes> {
    let mut out = Vec::new();
    for b in 0u8..0x80 {
        if cc.contains(b as char) {
            if out.len() == MAX_BRANCH_FIRST_BYTES {
                return None;
            }
            out.push(b);
        }
    }
    let high = !class_matches_no_non_ascii(cc);
    (!out.is_empty() || high).then_some(BranchFirstBytes { ascii: out, high })
}
