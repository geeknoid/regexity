//! Reduction unit tests for the `atomicity` pass.

use crate::ast::{LoopKind, Node};
use crate::dir::Dir;
use crate::follow::Follow;
use crate::reduce::atomicity::*;
use core::slice;

fn nested_single_loop(min: u32, max: u32, kind: LoopKind, outer_min: u32) -> Node {
    Node::Loop {
        child: Box::new(Node::SingleLoop {
            unit: crate::ast::SingleUnit::One('a'),
            min,
            max,
            kind,
        }),
        min: outer_min,
        max: u32::MAX,
        kind: LoopKind::Greedy,
    }
}

fn assert_nested_atomicity(node: &Node, expected: LoopKind) {
    use crate::reduce::budget::Budget;

    for dir in [Dir::Forward, Dir::Backward] {
        let following = [Node::One('b')];
        let promoted = try_make_atomic(node, &Follow::new(&following), false, dir);
        assert_eq!(
            promoted.is_some(),
            expected == LoopKind::Atomic,
            "{dir:?}: {node:?}"
        );
        let terminal = eliminate_ending_backtracking(node.clone(), dir, &mut Budget::new());
        assert!(
            matches!(terminal, Node::Loop { kind, .. } if kind == expected),
            "{dir:?}: terminal {terminal:?}"
        );
    }
}

#[test]
fn nested_bounded_or_lazy_runs_cannot_prove_a_unique_endpoint() {
    for (min, max, kind, outer_min) in [
        (2, 3, LoopKind::Greedy, 1),
        (2, 3, LoopKind::Atomic, 1),
        (1, u32::MAX, LoopKind::Lazy, 1),
        (2, u32::MAX, LoopKind::Greedy, 1),
        (2, u32::MAX, LoopKind::Atomic, 1),
        (1, u32::MAX, LoopKind::Greedy, 2),
    ] {
        assert_nested_atomicity(
            &nested_single_loop(min, max, kind, outer_min),
            LoopKind::Greedy,
        );
    }
    let mut bounded_outer = nested_single_loop(1, u32::MAX, LoopKind::Lazy, 1);
    if let Node::Loop { max, .. } = &mut bounded_outer {
        *max = 2;
    }
    assert_nested_atomicity(&bounded_outer, LoopKind::Greedy);
}

#[test]
fn fixed_width_and_maximal_run_bodies_retain_atomicity() {
    for outer_min in [0, 1, 2, 3] {
        assert_nested_atomicity(
            &nested_single_loop(2, 2, LoopKind::Greedy, outer_min),
            LoopKind::Atomic,
        );
    }
    for outer_min in [0, 1] {
        for inner_min in [0, 1] {
            for kind in [LoopKind::Greedy, LoopKind::Atomic] {
                assert_nested_atomicity(
                    &nested_single_loop(inner_min, u32::MAX, kind, outer_min),
                    LoopKind::Atomic,
                );
            }
        }
    }
}

#[test]
fn captured_and_atomic_wrappers_preserve_the_maximal_run_proof() {
    for kind in [LoopKind::Greedy, LoopKind::Atomic] {
        let mut node = nested_single_loop(1, u32::MAX, kind, 1);
        if let Node::Loop { child, .. } = &mut node {
            **child = Node::Capture {
                number: 1,
                name: None,
                child: child.clone(),
            };
        }
        assert_nested_atomicity(&node, LoopKind::Atomic);
        for dir in [Dir::Forward, Dir::Backward] {
            assert!(
                try_make_atomic(&node, &Follow::new(&[Node::One('b')]), true, dir).is_none(),
                "backreferences can observe the repeated capture"
            );
        }
        if let Node::Loop { child, .. } = &mut node {
            **child = Node::Atomic(child.clone());
        }
        assert_nested_atomicity(&node, LoopKind::Atomic);
    }
}

#[test]
fn contains_backref_recurses() {
    let br = Node::Backreference {
        index: 1,
        ignore_case: false,
    };
    assert!(contains_backref(&br));
    assert!(contains_backref(&Node::Concatenate(vec![
        Node::One('a'),
        br.clone()
    ])));
    assert!(contains_backref(&Node::Capture {
        number: 1,
        name: None,
        child: Box::new(br.clone())
    }));
    assert!(contains_backref(&Node::Loop {
        child: Box::new(br.clone()),
        min: 0,
        max: 1,
        kind: LoopKind::Greedy
    }));
    assert!(contains_backref(&Node::ExpressionConditional {
        cond: Box::new(Node::Empty),
        yes: Box::new(br),
        no: Box::new(Node::One('a')),
    }));
    assert!(!contains_backref(&Node::Concatenate(vec![
        Node::One('a'),
        Node::One('b')
    ])));
}

#[test]
fn loops_inside_a_terminal_repeated_body_use_the_next_iteration_as_follow() {
    use crate::ast::SingleUnit;
    use crate::char_class::{Builtin, CharClass};
    use crate::reduce::budget::Budget;

    let mut upper = CharClass::empty();
    upper.push_range('A', 'Z');
    let mut lower = CharClass::empty();
    lower.push_range('a', 'z');
    let body = Node::Concatenate(vec![
        Node::Set(upper),
        Node::SingleLoop {
            unit: SingleUnit::Set(lower),
            min: 1,
            max: u32::MAX,
            kind: LoopKind::Greedy,
        },
        Node::SingleLoop {
            unit: SingleUnit::Set(CharClass::builtin(Builtin::Space)),
            min: 0,
            max: u32::MAX,
            kind: LoopKind::Greedy,
        },
    ]);
    let root = Node::Loop {
        child: Box::new(body),
        min: 10,
        max: 100,
        kind: LoopKind::Greedy,
    };

    let reduced = make_loops_atomic(&root, Dir::Forward, &mut Budget::new());
    let Node::Loop { child, .. } = reduced else {
        panic!("outer loop disappeared");
    };
    let Node::Concatenate(parts) = child.as_ref() else {
        panic!("loop body stopped being a concatenation");
    };
    assert!(matches!(
        parts[1],
        Node::SingleLoop {
            kind: LoopKind::Atomic,
            ..
        }
    ));
    assert!(matches!(
        parts[2],
        Node::SingleLoop {
            kind: LoopKind::Atomic,
            ..
        }
    ));
}

#[test]
fn repeated_body_does_not_hide_the_outer_continuation() {
    use crate::ast::SingleUnit;
    use crate::reduce::budget::Budget;

    let body = Node::Concatenate(vec![
        Node::One('a'),
        Node::SingleLoop {
            unit: SingleUnit::One('b'),
            min: 0,
            max: u32::MAX,
            kind: LoopKind::Greedy,
        },
    ]);
    let root = Node::Concatenate(vec![
        Node::Loop {
            child: Box::new(body),
            min: 1,
            max: 2,
            kind: LoopKind::Greedy,
        },
        Node::One('b'),
    ]);

    let reduced = make_loops_atomic(&root, Dir::Forward, &mut Budget::new());
    let Node::Concatenate(root_parts) = reduced else {
        panic!("root stopped being a concatenation");
    };
    let Node::Loop { child, .. } = &root_parts[0] else {
        panic!("outer loop disappeared");
    };
    let Node::Concatenate(body_parts) = child.as_ref() else {
        panic!("loop body stopped being a concatenation");
    };
    assert!(matches!(
        body_parts[1],
        Node::SingleLoop {
            kind: LoopKind::Greedy,
            ..
        }
    ));
}

/// `(?:ab)+` next to `[bc]` is the shape the `one_width` disjunct admits and
/// `node_chars_within` would have rejected: two characters wide, so its first and
/// last classes differ. Which of the two faces the neighbour depends on the
/// direction of travel, so the same tree must be judged differently each way.
#[test]
fn a_two_edged_loop_body_is_judged_by_the_edge_that_faces_the_neighbour() {
    use crate::ast::SingleUnit;
    use crate::char_class::CharClass;

    // `(?:ab)+`
    let body = Node::Loop {
        child: Box::new(Node::Concatenate(vec![Node::One('a'), Node::One('b')])),
        min: 1,
        max: u32::MAX,
        kind: LoopKind::Greedy,
    };
    // The neighbour `[bc]`, which sits to the loop's *left* in the pattern.
    let mut bc = CharClass::empty();
    bc.push_char('b');
    bc.push_char('c');
    let neighbour = Node::Set(bc);

    // Forward, the neighbour that follows is some unrelated literal, and the edge
    // facing it is the body's last class `b` -- disjoint from `x`, so atomic.
    assert!(
        try_make_atomic(&body, &Follow::new(&[Node::One('x')]), false, Dir::Forward).is_some(),
        "a loop whose facing edge is disjoint from its follower must stay atomic"
    );

    // Backward, `[bc]` is what follows, and the edge facing it is the body's *last*
    // class `b`, which `[bc]` contains. Giving an iteration back is what lets the
    // `b` reach `[bc]`, so the loop must not be fixed atomic.
    assert!(
        try_make_atomic(
            &body,
            &Follow::new(slice::from_ref(&neighbour)),
            false,
            Dir::Backward
        )
        .is_none(),
        "a loop whose backward edge overlaps its backward neighbour must not be atomic"
    );

    // A single-width body has one edge, so direction cannot change the verdict.
    let one_wide = Node::SingleLoop {
        unit: SingleUnit::One('a'),
        min: 1,
        max: u32::MAX,
        kind: LoopKind::Greedy,
    };
    assert!(
        try_make_atomic(
            &one_wide,
            &Follow::new(slice::from_ref(&neighbour)),
            false,
            Dir::Forward
        )
        .is_some()
    );
    assert!(
        try_make_atomic(
            &one_wide,
            &Follow::new(slice::from_ref(&neighbour)),
            false,
            Dir::Backward
        )
        .is_some()
    );
}

/// The case that motivated [`atomicity_valid`] existing at all: `(?:z|cc)c+_`.
/// Forward, `c+` is followed by `_` and is soundly atomic. Backward -- which is
/// how the reverse inner-literal prefilter walks it -- `c+` is followed by
/// `z|cc`, whose edge set contains `c`, and the atomicity it inherited from the
/// forward pass would eat all three `c`s of `"ccc_"` and report no candidate.
#[test]
fn inherited_atomicity_is_rejected_when_the_other_direction_disagrees() {
    use crate::ast::SingleUnit;

    let tree = Node::Concatenate(vec![
        Node::Alternate(vec![Node::One('z'), Node::Multi("cc".into())]),
        Node::SingleLoop {
            unit: SingleUnit::One('c'),
            min: 1,
            max: u32::MAX,
            kind: LoopKind::Atomic,
        },
        Node::One('_'),
    ]);

    assert!(
        atomicity_valid(&tree, Dir::Forward),
        "forward, `c+` is followed by `_` and the atomicity it was given is sound"
    );
    assert!(
        !atomicity_valid(&tree, Dir::Backward),
        "backward, `c+` is followed by `z|cc` and the same atomicity is a missed match"
    );
}

/// The `last` flag is what makes the common `\w+foo` shape usable: nothing runs
/// after a node at the end of the walk, so its atomicity needs no justification.
/// Which end that is, is the whole question.
#[test]
fn a_node_at_the_end_of_the_walk_needs_no_justification() {
    use crate::ast::SingleUnit;

    // `\w+foo`, with the loop already atomic.
    let tree = Node::Concatenate(vec![
        Node::SingleLoop {
            unit: SingleUnit::Set(crate::char_class::CharClass::builtin(
                crate::char_class::Builtin::Word,
            )),
            min: 1,
            max: u32::MAX,
            kind: LoopKind::Atomic,
        },
        Node::Multi("foo".into()),
    ]);

    assert!(
        !atomicity_valid(&tree, Dir::Forward),
        "forward, `foo` follows `\\w+` and `f` is a word character, so the atomicity must be justified and is not"
    );
    assert!(
        atomicity_valid(&tree, Dir::Backward),
        "backward, `\\w+` is the last thing to run and nothing can backtrack into it"
    );
}

/// `last` must not cross into a loop body: every iteration has the next one after
/// it, so a body that ends the walk still has a successor. The identical subtree
/// answers differently depending only on whether a loop encloses it.
#[test]
fn being_last_does_not_survive_entering_a_loop_body() {
    use crate::ast::SingleUnit;
    use crate::char_class::{Builtin, CharClass};

    let atomic_run = Node::SingleLoop {
        unit: SingleUnit::Set(CharClass::builtin(Builtin::Word)),
        min: 1,
        max: u32::MAX,
        kind: LoopKind::Atomic,
    };

    // The flag is only consulted inside a concatenation -- a bare atomic loop
    // reached on its own is the caller's business, not this walk's -- so the pair
    // being compared is a one-element concatenation with and without a loop
    // around it.
    let seq = Node::Concatenate(vec![atomic_run]);

    assert!(
        atomicity_valid(&seq, Dir::Forward),
        "on its own the run ends the walk and needs no justification"
    );
    assert!(
        !atomicity_valid(
            &Node::Loop {
                child: Box::new(seq),
                min: 1,
                max: u32::MAX,
                kind: LoopKind::Greedy,
            },
            Dir::Forward
        ),
        "wrapped in a loop, the next iteration follows it and the atomicity is unjustified"
    );
}

/// A lookaround body walks in its own direction, not the caller's: `(?<=...)`
/// backward and `(?=...)` forward, whatever the outer walk is doing. Both
/// lookarounds below are asked about under *both* outer directions, so a body
/// that took its direction from the caller would be judged wrongly in half the
/// four cases.
#[test]
fn a_lookaround_body_is_judged_in_its_own_direction() {
    use crate::ast::SingleUnit;
    use crate::char_class::{Builtin, CharClass};

    // `\w+a` with the loop atomic: sound read backward (the loop ends the walk),
    // unsound read forward (`a` is a word character that follows it).
    let body = || {
        Node::Concatenate(vec![
            Node::SingleLoop {
                unit: SingleUnit::Set(CharClass::builtin(Builtin::Word)),
                min: 1,
                max: u32::MAX,
                kind: LoopKind::Atomic,
            },
            Node::One('a'),
        ])
    };
    let look = |behind| Node::Lookaround {
        negative: false,
        behind,
        child: Box::new(body()),
    };

    for outer_dir in [Dir::Forward, Dir::Backward] {
        assert!(
            atomicity_valid(&look(true), outer_dir),
            "a lookbehind body always walks backward (outer walk = {outer_dir:?})"
        );
        assert!(
            !atomicity_valid(&look(false), outer_dir),
            "a lookahead body always walks forward (outer walk = {outer_dir:?})"
        );
    }
}

/// `eliminate_ending_backtracking` makes the *last-executed* node atomic, and
/// which element of a concatenation that is, is exactly the direction of travel:
/// the final one going forward, the first one going backward. The same tree,
/// with a greedy run at each end, must come back with the opposite one rewritten.
#[test]
fn the_ending_node_is_the_one_the_direction_puts_last() {
    use crate::ast::SingleUnit;
    use crate::reduce::budget::Budget;

    let run = |c| Node::SingleLoop {
        unit: SingleUnit::One(c),
        min: 1,
        max: u32::MAX,
        kind: LoopKind::Greedy,
    };
    let kinds = |node: &Node| -> Vec<LoopKind> {
        let Node::Concatenate(v) = node else {
            panic!("expected a concatenation")
        };
        v.iter()
            .map(|n| match n {
                Node::SingleLoop { kind, .. } => *kind,
                other => panic!("expected a single-char loop, got {other:?}"),
            })
            .collect()
    };

    let tree = Node::Concatenate(vec![run('a'), run('b')]);

    let forward = eliminate_ending_backtracking(tree.clone(), Dir::Forward, &mut Budget::new());
    assert_eq!(
        kinds(&forward),
        vec![LoopKind::Greedy, LoopKind::Atomic],
        "forward, the last element is the one nothing can backtrack into"
    );

    let backward = eliminate_ending_backtracking(tree, Dir::Backward, &mut Budget::new());
    assert_eq!(
        kinds(&backward),
        vec![LoopKind::Atomic, LoopKind::Greedy],
        "backward, the first element is the one that executes last"
    );
}

/// The rewrite reaches through the wrappers that do not change execution order --
/// a capture, an atomic group, and every branch of an alternation -- and each
/// branch of an alternation is separately an ending, so all of them are rewritten
/// rather than just one. It stops at a node it does not understand, leaving it be.
#[test]
fn the_ending_rewrite_descends_through_transparent_wrappers() {
    use crate::ast::SingleUnit;
    use crate::reduce::budget::Budget;

    let run = Node::SingleLoop {
        unit: SingleUnit::One('a'),
        min: 1,
        max: u32::MAX,
        kind: LoopKind::Greedy,
    };
    let tree = Node::Concatenate(vec![
        Node::One('x'),
        Node::Alternate(vec![
            Node::Capture {
                number: 1,
                name: None,
                child: Box::new(run.clone()),
            },
            Node::Atomic(Box::new(run.clone())),
            Node::Multi("lit".into()),
        ]),
    ]);

    let out = eliminate_ending_backtracking(tree, Dir::Forward, &mut Budget::new());
    let Node::Concatenate(v) = &out else {
        panic!("expected a concatenation")
    };
    assert_eq!(v[0], Node::One('x'), "a non-ending element is untouched");
    let Node::Alternate(branches) = &v[1] else {
        panic!("expected an alternation")
    };
    let atomic_run = Node::SingleLoop {
        unit: SingleUnit::One('a'),
        min: 1,
        max: u32::MAX,
        kind: LoopKind::Atomic,
    };
    assert_eq!(
        branches[0],
        Node::Capture {
            number: 1,
            name: None,
            child: Box::new(atomic_run.clone())
        },
        "a capture is transparent to execution order"
    );
    assert_eq!(
        branches[1],
        Node::Atomic(Box::new(atomic_run)),
        "so is an atomic group"
    );
    assert_eq!(
        branches[2],
        Node::Multi("lit".into()),
        "a branch with nothing to make atomic is returned as it was"
    );
    assert_ne!(run, branches[0], "the greedy input was actually rewritten");
}

/// Exhausting the budget is not an error: the pass stops rewriting and hands back
/// the tree it was given, which is correct and merely slower to match.
#[test]
fn an_exhausted_budget_returns_the_tree_unchanged() {
    use crate::ast::SingleUnit;
    use crate::reduce::budget::Budget;

    let tree = Node::Concatenate(vec![Node::SingleLoop {
        unit: SingleUnit::One('a'),
        min: 1,
        max: u32::MAX,
        kind: LoopKind::Greedy,
    }]);
    let mut spent = Budget::with_remaining(0);
    assert_eq!(
        eliminate_ending_backtracking(tree.clone(), Dir::Forward, &mut spent),
        tree
    );
    assert_ne!(
        eliminate_ending_backtracking(tree.clone(), Dir::Forward, &mut Budget::new()),
        tree,
        "with a budget the same call does rewrite, so the assertion above is not vacuous"
    );
}

/// `av`'s conditional arms, reached through [`atomicity_valid`].
///
/// Both branches -- and, for the expression form, the condition -- have to be
/// walked: a conditional whose `no` branch carries unsound atomicity is exactly
/// as wrong as one whose `yes` branch does, because which branch runs is not
/// known until match time.
#[test]
fn atomicity_valid_walks_every_arm_of_a_conditional() {
    use crate::ast::SingleUnit;

    // `(?:z|cc)c+_` from the test above, whose backward atomicity is unsound.
    let unsound = || {
        Node::Concatenate(vec![
            Node::Alternate(vec![Node::One('z'), Node::Multi("cc".into())]),
            Node::SingleLoop {
                unit: SingleUnit::One('c'),
                min: 1,
                max: u32::MAX,
                kind: LoopKind::Atomic,
            },
            Node::One('_'),
        ])
    };
    let sound = || Node::One('b');

    let bref = |yes: Node, no: Node| Node::BackreferenceConditional {
        index: 1,
        yes: Box::new(yes),
        no: Box::new(no),
    };
    let expr = |cond: Node, yes: Node, no: Node| Node::ExpressionConditional {
        cond: Box::new(cond),
        yes: Box::new(yes),
        no: Box::new(no),
    };

    // Sound everywhere, in both directions.
    for dir in [Dir::Forward, Dir::Backward] {
        assert!(atomicity_valid(&bref(sound(), sound()), dir));
        assert!(atomicity_valid(&expr(sound(), sound(), sound()), dir));
    }

    // Unsound in `yes`, then in `no`. Forward both are fine, backward both are
    // not -- so an arm that reads one branch twice passes the forward half and
    // fails exactly one of these backward cases.
    for c in [bref(unsound(), sound()), bref(sound(), unsound())] {
        assert!(atomicity_valid(&c, Dir::Forward));
        assert!(!atomicity_valid(&c, Dir::Backward));
    }
    for c in [
        expr(sound(), unsound(), sound()),
        expr(sound(), sound(), unsound()),
    ] {
        assert!(atomicity_valid(&c, Dir::Forward));
        assert!(!atomicity_valid(&c, Dir::Backward));
    }

    // Unsound in the condition only, which the backreference form does not
    // have. This is the pair that tells the two arms apart.
    assert!(!atomicity_valid(
        &expr(unsound(), sound(), sound()),
        Dir::Backward
    ));
    assert!(atomicity_valid(&bref(sound(), sound()), Dir::Backward));
}

/// The rewrite stops mid-concatenation when the budget runs out, and what it has
/// already done stays done.
///
/// The per-element charge is quadratic in the number of children -- element `i`
/// is compared against every element after it -- so this is the pass's one
/// runaway, and the `break` is what bounds it. Exhausting it must leave a tree
/// that is merely un-optimized, never one that is half-rewritten into something
/// that means something else.
#[test]
fn the_atomic_rewrite_stops_where_the_budget_stops() {
    use crate::ast::{INFINITE, SingleUnit};
    use crate::reduce::budget::Budget;

    let tree = Node::Concatenate(vec![
        Node::SingleLoop {
            unit: SingleUnit::One('a'),
            min: 1,
            max: INFINITE,
            kind: LoopKind::Greedy,
        },
        Node::One('b'),
        Node::One('c'),
    ]);

    // Enough to enter the concatenation and each of its three children (one
    // unit each), leaving one -- so the loop's own charge for its successor
    // chain, two units for the `b` and the `c` after it, is the one that fails.
    let mut starved = Budget::with_remaining(5);
    assert_eq!(
        make_loops_atomic(&tree, Dir::Forward, &mut starved),
        tree,
        "a starved pass must hand back the tree it was given"
    );
    assert_ne!(
        make_loops_atomic(&tree, Dir::Forward, &mut Budget::new()),
        tree,
        "with a budget the same call does rewrite, so the assertion above is not vacuous"
    );
}

/// A concatenation with nothing in it has no last-executed node to make atomic.
///
/// Going forward the index of that node is `len - 1`, which for an empty vector
/// is `usize::MAX`; the pass has to answer "nothing to do" rather than index
/// with it. Reduction runs over whatever the parser and the earlier passes
/// produce, and an empty `Concatenate` is a value the AST admits, so the guard
/// is the difference between a no-op and a panic inside a proc macro.
#[test]
fn an_empty_concatenation_has_no_ending_node() {
    use crate::reduce::budget::Budget;

    let empty = Node::Concatenate(Vec::new());
    for dir in [Dir::Forward, Dir::Backward] {
        assert_eq!(
            eliminate_ending_backtracking(empty.clone(), dir, &mut Budget::new()),
            empty
        );
    }
}

/// The successor set has to cross a capture close, and must not cross a loop or
/// lookaround boundary.
///
/// These are the four decisions that make `Follow` threading sound, and each is a
/// single argument in `mla` that a plausible edit could change without any test
/// elsewhere noticing: passing `follow` where [`Follow::EMPTY`] belongs reads
/// exactly like the arms on either side of it. The behavioural consequences are
/// pinned separately in `tests/semantics_atomicity/loop_atomicity_scopes.rs`; these assert the tree
/// directly, so a failure names the arm rather than a wrong match.
mod follow_scopes {
    use crate::ast::{LoopKind, Node, SingleUnit};
    use crate::dir::Dir;
    use crate::reduce::atomicity::make_loops_atomic;
    use crate::reduce::budget::Budget;

    /// `b*`.
    fn b_star() -> Node {
        Node::SingleLoop {
            unit: SingleUnit::One('b'),
            min: 0,
            max: u32::MAX,
            kind: LoopKind::Greedy,
        }
    }

    fn cap(child: Node) -> Node {
        Node::Capture {
            number: 1,
            name: None,
            child: Box::new(child),
        }
    }

    /// Whether the single `b*` reachable in `node` came out atomic.
    fn b_star_is_atomic(node: &Node) -> bool {
        match node {
            Node::SingleLoop {
                unit: SingleUnit::One('b'),
                kind,
                ..
            } => *kind == LoopKind::Atomic,
            Node::Concatenate(v) | Node::Alternate(v) => v.iter().any(b_star_is_atomic),
            Node::Capture { child, .. }
            | Node::Atomic(child)
            | Node::Lookaround { child, .. }
            | Node::Loop { child, .. } => b_star_is_atomic(child),
            _ => false,
        }
    }

    fn reduced(node: Node) -> Node {
        make_loops_atomic(&node, Dir::Forward, &mut Budget::new())
    }

    /// P1 itself, at the level of the tree: `(b*)c` must reach the same verdict
    /// as the bare `b*c`, because a capture close hands control straight to `c`.
    #[test]
    fn a_capture_close_passes_its_successors_inward() {
        let bare = reduced(Node::Concatenate(vec![b_star(), Node::One('c')]));
        assert!(
            b_star_is_atomic(&bare),
            "`b*c`: `c` cannot match a `b`, so the loop has no second answer"
        );

        let captured = reduced(Node::Concatenate(vec![cap(b_star()), Node::One('c')]));
        assert!(
            b_star_is_atomic(&captured),
            "`(b*)c` must agree with `b*c`; disagreeing is P1, a factor of `n`"
        );
    }

    /// Only one branch of an alternation runs and all of them lead to the same
    /// place, so a branch ends where the alternation does.
    #[test]
    fn an_alternation_branch_passes_its_successors_inward() {
        let tree = reduced(Node::Concatenate(vec![
            Node::Alternate(vec![Node::One('a'), b_star()]),
            Node::One('c'),
        ]));
        assert!(
            b_star_is_atomic(&tree),
            "`(?:a|b*)c`: whichever branch runs, `c` is next"
        );
    }

    /// The one that is a wrong answer rather than a slow one. What follows an
    /// iteration of a loop body is the *next iteration*, and only the last one
    /// sees what follows the loop, so the body must start from `Follow::EMPTY`.
    /// Here the next iteration opens with `[ab]`, which overlaps `b` -- the loop
    /// does have a second answer, and `(?:[ab]b*){3}c` matching `"bbbc"` needs it.
    #[test]
    fn a_loop_body_does_not_inherit_what_follows_the_loop() {
        let mut ab = crate::char_class::CharClass::empty();
        ab.push_char('a');
        ab.push_char('b');
        let body = Node::Concatenate(vec![Node::Set(ab), b_star()]);
        let tree = reduced(Node::Concatenate(vec![
            Node::Loop {
                child: Box::new(body),
                min: 3,
                max: 3,
                kind: LoopKind::Greedy,
            },
            Node::One('c'),
        ]));
        assert!(
            !b_star_is_atomic(&tree),
            "`(?:[ab]b*){{3}}c`: the `c` after the loop is not what follows an \
             iteration -- the next iteration is, and it can match a `b`"
        );
    }

    /// A capture nested in a loop body inherits the body's empty scope, not the
    /// loop's successors. The two rules have to compose, and this is the pair
    /// most likely to be got wrong once `Capture` propagates at all.
    #[test]
    fn a_capture_inside_a_loop_body_inherits_the_bodys_empty_scope() {
        let mut ab = crate::char_class::CharClass::empty();
        ab.push_char('a');
        ab.push_char('b');
        let body = cap(Node::Concatenate(vec![Node::Set(ab), b_star()]));
        let tree = reduced(Node::Concatenate(vec![
            Node::Loop {
                child: Box::new(body),
                min: 3,
                max: 3,
                kind: LoopKind::Greedy,
            },
            Node::One('c'),
        ]));
        assert!(
            !b_star_is_atomic(&tree),
            "a capture must pass on the scope it was given, not invent the outer one"
        );
    }

    /// A lookaround body ends at the assertion boundary: control returns to the
    /// position the assertion started from, so the outer successors are not what
    /// runs after the body and are not what the body may be judged against.
    ///
    /// Unlike the loop-body rule, this one is **not** load-bearing for
    /// correctness, and saying so is the point of this comment. The tail of a
    /// lookaround body is in fact *unconditionally* atomic: nothing follows it
    /// inside the assertion, which merely has to succeed, so no shorter loop can
    /// rescue a body that failed. Handing the body the outer successors would
    /// therefore reason from a false premise -- those nodes run somewhere else,
    /// and for a lookbehind they are read from the wrong end as well -- to a
    /// conclusion that happens to hold anyway. This pins the premise, because a
    /// verdict that is right by luck stops being right when the code around it
    /// moves.
    ///
    /// `Follow::EMPTY` is the conservative answer rather than the strongest one:
    /// `eliminate_ending_backtracking` never enters a lookaround, so the
    /// unconditional atomicity is left on the table. That is a separate,
    /// unmeasured opportunity and not this change's business.
    #[test]
    fn a_lookaround_body_is_not_judged_against_the_outer_successors() {
        // `(?=[ab]b*)c`: the `b*` is last inside the assertion, so its own scope
        // is empty and a pass that fell through to the outer one would find the
        // `c` there and fix it atomic.
        let mut ab = crate::char_class::CharClass::empty();
        ab.push_char('a');
        ab.push_char('b');
        let tree = reduced(Node::Concatenate(vec![
            Node::Lookaround {
                negative: false,
                behind: false,
                child: Box::new(Node::Concatenate(vec![Node::Set(ab), b_star()])),
            },
            Node::One('c'),
        ]));
        assert!(
            !b_star_is_atomic(&tree),
            "the `c` after a lookahead does not run after the assertion's body"
        );
    }
}
