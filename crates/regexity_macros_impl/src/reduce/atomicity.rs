//! Turning greedy loops atomic when backtracking into them cannot help.
//!
//! The key performance pass: a loop that no later node could ever need to give
//! characters back to is one the emitted matcher never has to re-enter.

use core::mem;

use crate::ast::{INFINITE, LoopKind, Node};
use crate::char_class::CharClass;
use crate::dir::Dir;

use super::budget::Budget;
use crate::follow::Follow;

use super::disjoint::{content_disjoint_from_following, node_edge_class, unit_to_class};

/// Make greedy loops atomic when following nodes cannot match characters consumed
/// by the loop, so backtracking could not help.
pub(super) fn make_loops_atomic(node: &Node, dir: Dir, budget: &mut Budget) -> Node {
    // A backreference anywhere means a loop whose body captures groups must remain
    // able to backtrack (the capture value can affect a later backreference), so we
    // suppress general-loop atomicity in that case.
    let has_backref = contains_backref(node);
    mla(node, has_backref, dir, &Follow::EMPTY, budget)
}

/// Charge the budget for a disjointness test against `follow` before running it.
///
/// The ceiling exists because the pass is quadratic in the length of a
/// concatenation: the `i`th of `k` loops is tested against the `k - i` that
/// follow it, and 20 000 of them in a row measured ~107 ms unbudgeted. Counting
/// the chain costs the same walk the test itself does, so this at worst doubles
/// the work it bounds -- and charging first is what makes an over-long chain
/// stop the pass instead of merely being noticed afterwards.
fn charge_for(follow: &Follow<'_>, dir: Dir, budget: &mut Budget) -> bool {
    let len = follow.nodes(dir).count();
    budget.spend(u32::try_from(len).unwrap_or(u32::MAX))
}

/// `follow` is what runs once `node` finishes, which is how a loop at the end of
/// a group gets judged against what follows the *group*. Arms that hand control
/// somewhere other than `follow` -- a loop body to its own next iteration, a
/// lookaround body to the assertion boundary -- must start again from
/// [`Follow::EMPTY`], or they would test the loop against nodes that do not run
/// where they are assumed to.
fn mla(node: &Node, hb: bool, dir: Dir, follow: &Follow<'_>, budget: &mut Budget) -> Node {
    if !budget.spend(1) {
        return node.clone();
    }
    match node {
        Node::Concatenate(children) => {
            // Reduce children in reverse execution order, so that when a child is
            // reduced its own successors are already reduced and can be handed to
            // it as `follow`. Reducing forwards would either give a child its
            // *un*reduced successors, whose edge classes are only incidentally the
            // same, or need a second pass over the tree.
            let n = children.len();
            // Placeholders rather than clones: a slot is only ever read as some
            // other child's successor, and everything that executes after child
            // `i` has been filled by the time `i` is reached, so no `Empty` here
            // is ever looked at. Cloning the children first would deep-copy every
            // subtree in the pattern only to drop it again.
            let mut reduced: Vec<Node> = vec![Node::Empty; n];
            for k in (0..n).rev() {
                let i = dir.nth(n, k);
                // `following` and the slot being written are disjoint halves of
                // `reduced`, but only `split_at_mut` says so to the borrow checker.
                let (before, from_i) = reduced.split_at_mut(i);
                let (slot, after) = from_i.split_first_mut().expect("i < n");
                let subsequent: &[Node] = dir.select(after, before);
                *slot = mla(
                    &children[i],
                    hb,
                    dir,
                    &Follow::nested(subsequent, follow),
                    budget,
                );
            }
            Node::Concatenate(reduced)
        }
        // A greedy loop asks, wherever it sits, whether anything that runs after
        // it could want a character back. Asking here rather than only from the
        // `Concatenate` arm is what lets a loop that is the *whole* body of a
        // group be asked at all: `(b*)c` has no concatenation around its loop, so
        // for as long as the question was the enclosing sequence's to ask, nobody
        // asked it.
        Node::SingleLoop { .. } => {
            if !charge_for(follow, dir, budget) {
                return node.clone();
            }
            try_make_atomic(node, follow, hb, dir).unwrap_or_else(|| node.clone())
        }
        // What follows one iteration of a loop body is the next iteration, not
        // what follows the loop, and only the last iteration sees the latter.
        //
        // When the loop itself ends the pattern, that distinction becomes useful:
        // the next iteration is the only consuming continuation, while stopping
        // the loop succeeds without asking a later node for a character. Internal
        // loops may therefore be judged against the body's leading edge. If an
        // outer node does follow, keep the conservative empty successor set: an
        // internal loop must be disjoint from both possible continuations, and a
        // linear Follow cannot represent that choice.
        Node::Loop {
            child,
            min,
            max,
            kind,
        } => {
            let iteration_follow;
            let child_follow = if follow.nodes(dir).next().is_none() {
                iteration_follow = Follow::new(core::slice::from_ref(child.as_ref()));
                &iteration_follow
            } else {
                &Follow::EMPTY
            };
            let reduced = Node::Loop {
                child: Box::new(mla(child, hb, dir, child_follow, budget)),
                min: *min,
                max: *max,
                kind: *kind,
            };
            if !charge_for(follow, dir, budget) {
                // Out of budget: the loop is already reduced, just not made
                // atomic. Un-optimized is a fine answer; half-rewritten is not.
                return reduced;
            }
            try_make_atomic(&reduced, follow, hb, dir).unwrap_or(reduced)
        }
        // Every branch of an alternation is followed by whatever follows the
        // alternation itself.
        Node::Alternate(v) => {
            Node::Alternate(v.iter().map(|c| mla(c, hb, dir, follow, budget)).collect())
        }
        // The arm P1 is about. A capture is a pair of brackets around a
        // subexpression; control leaves the close and goes straight to whatever
        // follows the group, so the group's successors are its child's too.
        Node::Capture {
            number,
            name,
            child,
        } => Node::Capture {
            number: *number,
            name: name.clone(),
            child: Box::new(mla(child, hb, dir, follow, budget)),
        },
        // An atomic group's last loop is unconditionally atomic -- nothing outside
        // may backtrack into it, which is what the group means -- so passing the
        // outer successors merely proves a weaker fact than the one available.
        // `eliminate_ending_backtracking` is what claims the stronger one.
        Node::Atomic(child) => Node::Atomic(Box::new(mla(child, hb, dir, follow, budget))),
        // A lookaround body walks in its own direction regardless of the outer one:
        // `(?<=...)` always backward, `(?=...)` always forward. It also *ends* at
        // the assertion boundary rather than falling through to the outer
        // successors, so those do not carry in.
        Node::Lookaround {
            negative,
            behind,
            child,
        } => Node::Lookaround {
            negative: *negative,
            behind: *behind,
            child: Box::new(mla(child, hb, Dir::from(*behind), &Follow::EMPTY, budget)),
        },
        Node::BackreferenceConditional { index, yes, no } => Node::BackreferenceConditional {
            index: *index,
            yes: Box::new(mla(yes, hb, dir, follow, budget)),
            no: Box::new(mla(no, hb, dir, follow, budget)),
        },
        Node::ExpressionConditional { cond, yes, no } => Node::ExpressionConditional {
            // The condition is an assertion: it is tested and control returns to
            // the chosen arm, so the outer successors do not run after it.
            cond: Box::new(mla(cond, hb, dir, &Follow::EMPTY, budget)),
            yes: Box::new(mla(yes, hb, dir, follow, budget)),
            no: Box::new(mla(no, hb, dir, follow, budget)),
        },
        other => other.clone(),
    }
}

/// Whether the atomicity already recorded in `node` is justified for a matcher
/// that walks it in direction `dir`.
///
/// [`LoopKind::Atomic`] gets into a tree from three places: a possessive
/// quantifier or atomic group in the pattern, [`make_loops_atomic`], and
/// [`eliminate_ending_backtracking`]. The last two decide by looking at what runs
/// *after* a loop, and which neighbour that is depends on the direction of the
/// walk — which is why [`reduce`](super::reduce) takes the direction at all.
///
/// A prefilter that walks part of the tree in the *opposite* direction to the one
/// it was reduced for therefore inherits a decision made about the wrong
/// neighbour. `(?:z|cc)c+_` is the case that motivated this: forward, `c+` is
/// followed by `_` and is safely atomic, but the reverse inner-literal prefilter
/// walks `(?:z|cc)c+` backward from the `_`, where `c+` is followed by `z|cc`,
/// whose first set contains `c`. Emitted atomic, the backward walk consumed all
/// three `c`s of `"ccc_"`, could not give one back, and reported no candidate at
/// all — a missed match, not a slow one.
///
/// A hand-written possessive is atomic in both directions and is still rejected
/// here, because nothing in the tree distinguishes it from a derived one. The
/// callers only lose a prefilter, so the cost of that confusion is bounded.
pub(crate) fn atomicity_valid(node: &Node, dir: Dir) -> bool {
    av(node, contains_backref(node), dir, true, &Follow::EMPTY)
}

/// `last` tracks whether `node` runs at the very end of the walk, where nothing
/// follows it and atomicity is unconditionally sound. It is what makes the common
/// `\w+foo` shape usable: walked backward from `foo`, `\w+` has no successor.
/// It cannot cross into a loop body, whose iterations each have the next one
/// after them.
///
/// `follow` mirrors the one [`mla`] threads, and for the same reason: without it
/// this would reject, in *every* direction, the group-crossing atomicity that
/// pass now derives, and the callers would silently lose their prefilters.
/// The two must agree arm for arm or the disagreement shows up as a missing
/// optimization that no test names.
fn av(node: &Node, hb: bool, dir: Dir, last: bool, follow: &Follow<'_>) -> bool {
    match node {
        Node::Concatenate(v) => {
            let ending = dir.last_index(v.len());
            v.iter().enumerate().all(|(i, cur)| {
                let cur_last = last && i == ending;
                let scope = Follow::nested(dir.following(v, i), follow);
                av(cur, hb, dir, cur_last, &scope)
            })
        }
        Node::Alternate(v) => v.iter().all(|c| av(c, hb, dir, last, follow)),
        Node::Capture { child, .. } | Node::Atomic(child) => av(child, hb, dir, last, follow),
        // A loop is checked wherever it sits, not only as a child of a
        // concatenation. This used to fall through to the catch-all below, which
        // answers `true`, and that was safe only for as long as `mla` created
        // atomic loops nowhere else. Once it could, a loop that was a capture's
        // whole body -- `\[([^\]]+)\] "` is the shape that caught it -- was
        // validated without being looked at, and the reverse literal prefilter it
        // gated then walked backward into a loop that could not give a character
        // back. That is a missed match, not a slow one.
        Node::Loop { child, .. } => {
            av(child, hb, dir, false, &Follow::EMPTY)
                && loop_atomicity_valid(node, hb, dir, last, follow)
        }
        Node::SingleLoop { .. } => loop_atomicity_valid(node, hb, dir, last, follow),
        // A lookaround body walks in its own direction and ends on its own.
        Node::Lookaround { child, behind, .. } => {
            av(child, hb, Dir::from(*behind), true, &Follow::EMPTY)
        }
        Node::BackreferenceConditional { yes, no, .. } => {
            av(yes, hb, dir, last, follow) && av(no, hb, dir, last, follow)
        }
        Node::ExpressionConditional { cond, yes, no } => {
            av(cond, hb, dir, false, &Follow::EMPTY)
                && av(yes, hb, dir, last, follow)
                && av(no, hb, dir, last, follow)
        }
        _ => true,
    }
}

/// Whether one loop's recorded atomicity survives being walked in `dir`.
///
/// Anything that is not an atomic loop is nothing to justify, and a loop that
/// runs last has no successor that could want a character back.
fn loop_atomicity_valid(node: &Node, hb: bool, dir: Dir, last: bool, follow: &Follow<'_>) -> bool {
    if last {
        return true;
    }
    as_greedy(node).is_none_or(|greedy| try_make_atomic(&greedy, follow, hb, dir).is_some())
}

/// The greedy counterpart of an atomic loop, for asking `try_make_atomic` whether
/// it would reach the same verdict in another direction. `None` for anything that
/// is not an atomic loop.
fn as_greedy(node: &Node) -> Option<Node> {
    match node {
        Node::SingleLoop {
            unit,
            min,
            max,
            kind: LoopKind::Atomic,
        } => Some(Node::SingleLoop {
            unit: unit.clone(),
            min: *min,
            max: *max,
            kind: LoopKind::Greedy,
        }),
        Node::Loop {
            child,
            min,
            max,
            kind: LoopKind::Atomic,
        } => Some(Node::Loop {
            child: child.clone(),
            min: *min,
            max: *max,
            kind: LoopKind::Greedy,
        }),
        _ => None,
    }
}

/// Whether the tree contains any backreference (incl. backreference conditionals).
pub(crate) fn contains_backref(node: &Node) -> bool {
    match node {
        Node::Backreference { .. } | Node::BackreferenceConditional { .. } => true,
        // A call runs a group defined elsewhere in the tree, which this walk
        // does not descend into -- and several callers ask about a *slice* of a
        // concatenation, where the called group is certainly not in view. Answer
        // yes, which only ever costs an optimization.
        Node::SubroutineCall { .. } => true,
        Node::Concatenate(v) | Node::Alternate(v) => v.iter().any(contains_backref),
        Node::Capture { child, .. }
        | Node::Atomic(child)
        | Node::Lookaround { child, .. }
        | Node::Loop { child, .. } => contains_backref(child),
        Node::ExpressionConditional { cond, yes, no } => {
            contains_backref(cond) || contains_backref(yes) || contains_backref(no)
        }
        _ => false,
    }
}

/// Whether `node` contains a capturing group.
pub(crate) fn contains_capture(node: &Node) -> bool {
    match node {
        Node::Capture { .. } => true,
        // `\K` writes the reported start of the match, which makes *which*
        // candidate produced a span observable -- the very thing the callers of
        // this ask about before reordering candidates. A call writes slots too,
        // and though it restores them, the group it runs is out of view here.
        Node::MatchStartReset | Node::SubroutineCall { .. } => true,
        Node::Concatenate(v) | Node::Alternate(v) => v.iter().any(contains_capture),
        Node::Atomic(child) | Node::Lookaround { child, .. } | Node::Loop { child, .. } => {
            contains_capture(child)
        }
        Node::ExpressionConditional { cond, yes, no } => {
            contains_capture(cond) || contains_capture(yes) || contains_capture(no)
        }
        Node::BackreferenceConditional { yes, no, .. } => {
            contains_capture(yes) || contains_capture(no)
        }
        _ => false,
    }
}

/// Whether a general greedy loop over `child` ends in the same place on every
/// path that reaches its end, returning the body's edge class when it does.
///
/// This is the half of the atomicity test that is about the loop itself rather
/// than about what follows it, and it is what makes atomicity mean "the loop has
/// no second answer" instead of merely "no later token wants one". Two
/// independent things guarantee a unique end, and a body needs either one:
///
/// - **One width.** Every path of `k` iterations ends at `start + k*w`, and
///   greedy finds the largest feasible `k`, so the end is unique.
/// - **The body's first answer consumes a maximal character run**, *and* the
///   loop needs at most one iteration. There is then no remaining character
///   from that class to consume. This is what keeps `(a+)+b` atomic.
///
/// A body with neither has a third degree of freedom: it can re-match the same
/// iteration at a different length and end somewhere else without giving
/// anything back. `(?:a|ab)+c` on "abc" is the case -- the loop takes `a`, `c`
/// meets `b` and fails, and the answer needs that iteration retried as `ab`,
/// which atomicity forbids.
///
/// Class containment alone does not establish the second condition:
/// `(?:a{2,3})+b` on "aaaab" needs to repartition the run as `aa` + `aa`,
/// and `(?:a+?){1,2}b` on "aaab" needs an inner match to expand. Neither
/// body's first answer consumes the whole run.
///
/// `min` is the reason the second condition carries a rider. Even a maximal
/// first iteration can leave later mandatory iterations starved: `(a+){2}b`
/// on "aab" needs to give back an `a`. A fixed-width body does not need the
/// rider, because there the count is determined by the end position.
///
/// Captures are held back when the pattern has a backreference, because their
/// values may still be read after the loop has committed.
fn general_loop_ends_uniquely(
    child: &Node,
    min: u32,
    has_backref: bool,
    dir: Dir,
) -> Option<CharClass> {
    if has_backref && contains_capture(child) {
        return None;
    }
    let content = node_edge_class(child, dir)?;
    let (lo, hi) = child.width();
    let one_width = lo == hi && hi != INFINITE;
    (one_width || (min <= 1 && consumes_maximal_run(child))).then_some(content)
}

/// A successful first answer consumes the entire run, without a minimum that
/// could leave a nonempty remainder too short for another iteration.
fn consumes_maximal_run(node: &Node) -> bool {
    match node {
        Node::SingleLoop {
            min,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Atomic,
            ..
        } => *min <= 1,
        Node::Capture { child, .. } | Node::Atomic(child) => consumes_maximal_run(child),
        _ => false,
    }
}

/// Return an atomic version of a greedy loop when it is safe given following nodes.
pub(super) fn try_make_atomic(
    node: &Node,
    follow: &Follow<'_>,
    has_backref: bool,
    dir: Dir,
) -> Option<Node> {
    match node {
        Node::SingleLoop {
            unit,
            min,
            max,
            kind: LoopKind::Greedy,
        } => {
            let content = unit_to_class(unit);
            content_disjoint_from_following(&content, follow, dir).then(|| Node::SingleLoop {
                unit: unit.clone(),
                min: *min,
                max: *max,
                kind: LoopKind::Atomic,
            })
        }
        Node::Loop {
            child,
            min,
            max,
            kind: LoopKind::Greedy,
        } => {
            let content = general_loop_ends_uniquely(child, *min, has_backref, dir)?;
            content_disjoint_from_following(&content, follow, dir).then(|| Node::Loop {
                child: child.clone(),
                min: *min,
                max: *max,
                kind: LoopKind::Atomic,
            })
        }
        _ => None,
    }
}

/// Make last-executed nodes atomic because nothing can backtrack into them.
///
/// The last node to execute is the concatenation's final element going forward and its
/// first element going backward.
pub(super) fn eliminate_ending_backtracking(node: Node, dir: Dir, budget: &mut Budget) -> Node {
    let hb = contains_backref(&node);
    eeb(node, hb, dir, budget)
}

fn eeb(node: Node, hb: bool, dir: Dir, budget: &mut Budget) -> Node {
    if !budget.spend(1) {
        return node;
    }
    match node {
        // A greedy single-char loop at the end never benefits from backtracking.
        Node::SingleLoop {
            unit,
            min,
            max,
            kind: LoopKind::Greedy,
        } => Node::SingleLoop {
            unit,
            min,
            max,
            kind: LoopKind::Atomic,
        },
        // A general loop at the end is the same argument, and it buys more than
        // speed: `emit_atomic_general_loop` drives its iterations with a `while`
        // rather than a recursion, so a loop that reaches here stops turning
        // haystack length into native stack depth.
        //
        // The conditions are not relaxed for being at the end, because `min` can
        // still fail *inside* the loop and send it looking for another way to
        // reach the count -- which is the freedom `try_make_atomic` weighs. What
        // being at the end supplies is the empty `subsequent`, and with nothing
        // following, the disjointness half of that test is free.
        Node::Loop {
            child,
            min,
            max,
            kind: LoopKind::Greedy,
        } => {
            let kind = if general_loop_ends_uniquely(&child, min, hb, dir).is_some() {
                LoopKind::Atomic
            } else {
                LoopKind::Greedy
            };
            Node::Loop {
                child,
                min,
                max,
                kind,
            }
        }
        Node::Concatenate(mut v) => {
            let idx = dir.last_index(v.len());
            if let Some(slot) = v.get_mut(idx) {
                let taken = mem::replace(slot, Node::Empty);
                *slot = eeb(taken, hb, dir, budget);
            }
            Node::Concatenate(v)
        }
        Node::Alternate(v) => {
            Node::Alternate(v.into_iter().map(|c| eeb(c, hb, dir, budget)).collect())
        }
        Node::Capture {
            number,
            name,
            child,
        } => Node::Capture {
            number,
            name,
            child: Box::new(eeb(*child, hb, dir, budget)),
        },
        Node::Atomic(child) => Node::Atomic(Box::new(eeb(*child, hb, dir, budget))),
        other => other,
    }
}
