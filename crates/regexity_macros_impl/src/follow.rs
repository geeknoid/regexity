//! What runs after a node, walking outwards through the scopes enclosing it.
//!
//! # Why this is shared
//!
//! Two passes need the same fact and reached it eight months apart.
//! [`emit::analysis`](crate::emit::analysis) needs it to decide whether a loop
//! is ambiguous against its continuation, and got it right: its `Follow` walked
//! outwards through every enclosing concatenation. [`reduce::atomicity`] needs
//! the same fact to decide whether a loop can be made atomic, and did *not*: it
//! read only the rest of the immediately enclosing concatenation and threw the
//! successor set away at every other arm. A loop at the end of a capturing group
//! was therefore judged against nothing at all, and `(_?\w+?b*)1` ran a factor
//! of `n` slower than the identical `_?\w+?b*1` — the entry recorded as P1.
//!
//! Two copies of one idea, one of them wrong, is how that gap lasted. There is
//! now one copy.
//!
//! # Why a cons list
//!
//! The continuation of a node is assembled from every scope it is nested in, and
//! those slices live in different stack frames. Flattening them into a `Vec`
//! would allocate at every child of every concatenation to build a tail that is
//! almost never read: both consumers stop at the first node that must consume a
//! character, which is usually the very next one. Borrowing the caller's frames
//! instead keeps both passes off the allocator.
//!
//! # What this type does not decide
//!
//! Correctness lives in who *builds* one of these. A scope may extend its
//! successors outward only when finishing the node really does hand control to
//! them. A capture close does; an alternation branch does. A loop body normally
//! has both its next iteration and the outer continuation available, a choice
//! this linear type cannot represent, so it starts again from [`Follow::EMPTY`].
//! The atomicity pass has one narrower exception: when the outer loop ends the
//! pattern, only the next iteration can consume, and that single successor is
//! representable. A lookaround body still ends at the assertion boundary and
//! starts from empty. Getting these scopes wrong is a wrong answer, not a slow
//! one.
//!
//! [`reduce::atomicity`]: crate::reduce

use core::iter;

use crate::ast::Node;
use crate::dir::Dir;

/// The nodes that run after some node completes, innermost scope first.
#[derive(Clone, Copy)]
pub(crate) struct Follow<'a> {
    /// Successors within one scope, in tree order. [`Dir`] decides which end of
    /// it runs first, so this is never pre-reversed.
    local: &'a [Node],
    /// The scope this one is nested in, entered once `local` is exhausted.
    outer: Option<&'a Self>,
    len: usize,
}

impl<'a> Follow<'a> {
    /// Nothing follows: the end of the pattern, or a scope whose successors do
    /// not carry outward.
    pub(crate) const EMPTY: Follow<'static> = Follow {
        local: &[],
        outer: None,
        len: 0,
    };

    /// A scope with successors of its own and nothing known outside it.
    pub(crate) fn new(local: &'a [Node]) -> Self {
        Self {
            local,
            outer: None,
            len: local.len(),
        }
    }

    /// A scope with successors of its own, falling through to `outer`.
    pub(crate) fn nested(local: &'a [Node], outer: &'a Self) -> Self {
        Self {
            local,
            outer: Some(outer),
            len: local.len().saturating_add(outer.len),
        }
    }

    /// The successors in this scope alone, in tree order.
    pub(crate) fn local(&self) -> &'a [Node] {
        self.local
    }

    /// The enclosing scope, reached once this one is exhausted.
    pub(crate) fn outer(&self) -> Option<&'a Self> {
        self.outer
    }

    pub(crate) fn len(&self) -> usize {
        self.len
    }

    /// Every successor out to the end of the pattern, in the order a matcher
    /// walking in `dir` reaches them.
    ///
    /// Callers stop at the first node that must consume a character, so this is
    /// lazy by construction; nothing here materializes a level it does not
    /// reach.
    pub(crate) fn nodes(&self, dir: Dir) -> impl Iterator<Item = &'a Node> {
        let mut scope = Some(*self);
        let mut k = 0usize;
        iter::from_fn(move || {
            loop {
                let level = scope?;
                let n = level.local.len();
                if k < n {
                    let node = &level.local[dir.nth(n, k)];
                    k += 1;
                    return Some(node);
                }
                scope = level.outer.copied();
                k = 0;
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Follow;
    use crate::ast::Node;
    use crate::dir::Dir;

    fn names(f: &Follow<'_>, dir: Dir) -> String {
        f.nodes(dir)
            .map(|n| match n {
                Node::One(c) => *c,
                _ => '?',
            })
            .collect()
    }

    #[test]
    fn empty_follows_nothing() {
        for dir in [Dir::Forward, Dir::Backward] {
            assert_eq!(names(&Follow::EMPTY, dir), "");
            assert!(Follow::EMPTY.outer().is_none());
            assert!(Follow::EMPTY.local().is_empty());
        }
    }

    /// The whole point of the type: an inner scope is exhausted before the
    /// enclosing one is entered, so a loop at the end of a group still sees what
    /// follows the group.
    #[test]
    fn an_inner_scope_runs_before_the_scope_enclosing_it() {
        let outer = [Node::One('x'), Node::One('y')];
        let inner = [Node::One('a'), Node::One('b')];
        let o = Follow::new(&outer);
        let f = Follow::nested(&inner, &o);
        assert_eq!(names(&f, Dir::Forward), "abxy");
        assert_eq!(f.len(), f.nodes(Dir::Forward).count());
        assert_eq!(f.len(), f.nodes(Dir::Backward).count());
    }

    /// Each level is in tree order and reversed independently: backward, the
    /// inner scope is still walked before the outer one, but each is read from
    /// its own far end.
    #[test]
    fn backward_reverses_within_a_level_and_not_across_levels() {
        let outer = [Node::One('x'), Node::One('y')];
        let inner = [Node::One('a'), Node::One('b')];
        let o = Follow::new(&outer);
        let f = Follow::nested(&inner, &o);
        assert_eq!(names(&f, Dir::Backward), "bayx");
    }

    /// An empty level is a real case -- a loop last in its group has one -- and
    /// must be stepped over rather than ending the walk.
    #[test]
    fn an_empty_level_does_not_end_the_walk() {
        let outer = [Node::One('x')];
        let o = Follow::new(&outer);
        let f = Follow::nested(&[], &o);
        let g = Follow::nested(&[], &f);
        for dir in [Dir::Forward, Dir::Backward] {
            assert_eq!(names(&g, dir), "x", "{dir:?}");
            assert_eq!(g.len(), g.nodes(dir).count());
        }
    }

    #[test]
    fn levels_nest_to_arbitrary_depth() {
        let a = [Node::One('a')];
        let b = [Node::One('b')];
        let c = [Node::One('c')];
        let fa = Follow::new(&a);
        let fb = Follow::nested(&b, &fa);
        let fc = Follow::nested(&c, &fb);
        assert_eq!(names(&fc, Dir::Forward), "cba");
        assert_eq!(fc.len(), fc.nodes(Dir::Forward).count());
    }
}
