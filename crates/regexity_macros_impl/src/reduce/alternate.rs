//! Reductions over a set of alternative branches.

use core::iter::once;
use core::slice;

use crate::ast::{LoopKind, Node};
use crate::char_class::CharClass;
use crate::dir::Dir;

use super::budget::Budget;
use super::disjoint::{FirstSet, adjacent_required_set_nodes, classes_disjoint};
use super::driver::reduce_node;
use super::node_facts::{is_zero_width, node_as_unit};

/// Reduce an alternation by flattening branches and applying local simplifications.
pub(super) fn reduce_alternation(branches: Vec<Node>, budget: &mut Budget) -> Node {
    // Reduce and flatten branches while dropping `Nothing`.
    let mut flat: Vec<Node> = Vec::with_capacity(branches.len());
    for b in branches {
        match reduce_node(b, budget) {
            Node::Alternate(inner) => flat.extend(inner),
            Node::Nothing => {}
            other => flat.push(other),
        }
    }

    // Merge an all-single-character alternation into a single Set: `a|b|c` -> `[abc]`.
    merge_single_char_branches(&mut flat);

    // Lift a shared leading assertion out of branches: `^foo|^bar` -> `^(?:foo|bar)`.
    // Without this the alternation looks unanchored to the emitter, which then
    // scans the whole haystack for candidate starts only to reject each one.
    if let Some(n) = try_extract_common_assertion(&flat) {
        return reduce_node(n, budget);
    }

    // Factor a common leading literal out of branches: `cat|car` -> `ca(?:t|r)`.
    // This also enables switch-on-first-char optimization on the residual alternation.
    if let Some(n) = try_extract_common_prefix(&flat) {
        return reduce_node(n, budget);
    }

    // Factor a common trailing literal out of branches: `[0-9]+ing|[A-Z]+ing` ->
    // `(?:[0-9]+|[A-Z]+)ing`. This is what lets the required-literal prefilter
    // see a literal every branch needs; see `try_extract_common_suffix`.
    if let Some(n) = try_extract_common_suffix(&flat) {
        return reduce_node(n, budget);
    }

    // `X|` -> `X?`, `|X` -> `X??`.
    if flat.len() == 2 {
        if matches!(flat[1], Node::Empty) {
            let x = flat.remove(0);
            return reduce_node(make_optional(x, LoopKind::Greedy), budget);
        }
        if matches!(flat[0], Node::Empty) {
            let x = flat.remove(1);
            return reduce_node(make_optional(x, LoopKind::Lazy), budget);
        }
    }

    Node::alternate(flat)
}

/// Factor a common leading zero-width assertion out of alternation branches.
///
/// `^a|^b` and `^(?:a|b)` describe the same language, but only the second form
/// tells the emitter the whole pattern is anchored. Only [`is_zero_width`] nodes
/// are lifted: they consume nothing, capture nothing and cannot fail differently
/// on a second evaluation, so lifting one is unconditionally equivalence-preserving
/// and leaves every capture group's number and span untouched.
fn try_extract_common_assertion(branches: &[Node]) -> Option<Node> {
    if branches.len() < 2 {
        return None;
    }
    let head = leading_assertion(&branches[0])?;
    if branches
        .iter()
        .skip(1)
        .any(|branch| leading_assertion(branch) != Some(head))
    {
        return None;
    }
    let rests = branches
        .iter()
        .map(|branch| decompose_leading_assertion(branch).map(|(_, rest)| rest))
        .collect::<Option<Vec<_>>>()?;
    Some(Node::concat(vec![head.clone(), Node::alternate(rests)]))
}

fn leading_assertion(node: &Node) -> Option<&Node> {
    match node {
        n if is_zero_width(n) => Some(n),
        Node::Concatenate(v) => v.first().filter(|first| is_zero_width(first)),
        _ => None,
    }
}

/// Split a branch into its single leading zero-width assertion and the rest.
fn decompose_leading_assertion(node: &Node) -> Option<(&Node, Node)> {
    match node {
        n if is_zero_width(n) => Some((n, Node::Empty)),
        Node::Concatenate(v) => match v.first() {
            Some(first) if is_zero_width(first) => Some((first, Node::concat(v[1..].to_vec()))),
            _ => None,
        },
        _ => None,
    }
}

/// Factor a common leading literal out of alternation branches.
pub(super) fn try_extract_common_prefix(branches: &[Node]) -> Option<Node> {
    if branches.len() < 2 {
        return None;
    }
    let mut decomp: Vec<_> = branches
        .iter()
        .map(|branch| {
            let (literal, rest) = literal_parts(branch, Dir::Forward);
            (literal_chars(literal).peekable(), rest)
        })
        .collect();
    let mut prefix = Vec::new();
    while let Some(ch) = decomp[0].0.peek().copied() {
        if decomp
            .iter_mut()
            .any(|(literal, _)| literal.peek() != Some(&ch))
        {
            break;
        }
        prefix.push(ch);
        for (literal, _) in &mut decomp {
            literal.next();
        }
    }
    if prefix.is_empty() {
        return None;
    }
    let mut new_branches = Vec::with_capacity(decomp.len());
    for (lit, rest) in decomp {
        let mut parts = Vec::with_capacity(2);
        if let Some(literal) = literal_remainder(lit) {
            parts.push(literal);
        }
        let rest = Node::concat(rest.to_vec());
        if !matches!(rest, Node::Empty) {
            parts.push(rest);
        }
        new_branches.push(Node::concat(parts));
    }
    let prefix_node = literal_node_from_chars(&prefix);
    Some(Node::concat(vec![
        prefix_node,
        Node::alternate(new_branches),
    ]))
}

/// Factor a common trailing literal out of alternation branches:
/// `[0-9]+ing|[A-Z]+ing` -> `(?:[0-9]+|[A-Z]+)ing`.
///
/// This is the mirror of `try_extract_common_prefix`, but it is not here for the
/// same reason. Sharing the trailing bytes saves almost nothing on its own —
/// LLVM already merges the duplicated comparisons. What it buys is a *prefilter*:
/// `detect_reverse_inner` only inspects a `Concatenate` root, so an alternation
/// never reaches it, and a pattern whose every branch requires the same literal
/// gets no literal prefilter at all. Factoring turns the root into a
/// concatenation ending in that literal, so the required-literal machinery fires
/// and `next_start` becomes a `memmem` skip-scan instead of a scan over the union
/// of the branches' first bytes.
///
/// Soundness: only literal nodes move, so no capture group changes span or
/// number, and an alternation is transparent to backtracking, so branch priority
/// is unchanged — `P1 L|P2 L` and `(?:P1|P2)L` try `P1` then `P2` alike.
///
/// The catch is the prefilter this exists to enable. `emit_next_start` walks the
/// factored prefix *backward* from the literal and requires that walk to report
/// the **leftmost** reachable start, because `next_start` returning a position
/// past a real match silently drops it. A backward alternation returns the first
/// branch that succeeds, not the leftmost start, so `([0-9]+)ing|([0-9a-z]+)ing`
/// on `"a9ing"` would report a start of 1 and lose the match at 0.
///
/// So branches are factored only when at most one of them can match backward at
/// all: every remainder must *require* a character adjacent to the literal, and
/// those required sets must be pairwise disjoint. Then "first branch that
/// succeeds" and "leftmost start" coincide — and, because only one branch is
/// ever viable, branch order stops being observable at all, which is what makes
/// the re-bracketing safe rather than merely plausible.
///
/// Branches that are entirely literal (`ab|xb`) are refused even though the
/// disjointness gate would accept them: a wholly literal alternation is already
/// served better by the Teddy / Aho-Corasick literal-set prefilter, and
/// factoring it away hides it from that path.
pub(super) fn try_extract_common_suffix(branches: &[Node]) -> Option<Node> {
    if branches.len() < 2 {
        return None;
    }
    let mut decomp: Vec<_> = branches
        .iter()
        .map(|branch| {
            let (literal, rest) = literal_parts(branch, Dir::Backward);
            (literal_chars(literal).rev().peekable(), rest)
        })
        .collect();
    // Every branch must keep a non-empty prefix and contribute a literal tail.
    if decomp.iter_mut().any(|(lit, rest)| {
        lit.peek().is_none() || rest.iter().all(|node| matches!(node, Node::Empty))
    }) {
        return None;
    }
    let mut suffix = Vec::new();
    while let Some(ch) = decomp[0].0.peek().copied() {
        if decomp
            .iter_mut()
            .any(|(literal, _)| literal.peek() != Some(&ch))
        {
            break;
        }
        suffix.push(ch);
        for (literal, _) in &mut decomp {
            literal.next();
        }
    }
    if suffix.is_empty() {
        return None;
    }
    // Only one branch may be reachable by the backward prefix walk; see above.
    let adjacent: Vec<CharClass> = decomp
        .iter_mut()
        .map(|(lit, rest)| {
            if let Some(ch) = lit.peek() {
                Some(CharClass::single(*ch))
            } else {
                match adjacent_required_set_nodes(rest, Dir::Backward) {
                    FirstSet::Required(Some(cc)) => Some(cc),
                    _ => None,
                }
            }
        })
        .collect::<Option<Vec<_>>>()?;
    for (i, a) in adjacent.iter().enumerate() {
        for b in &adjacent[i + 1..] {
            if !classes_disjoint(a, b) {
                return None;
            }
        }
    }
    let mut new_branches = Vec::with_capacity(decomp.len());
    for (lit, rest) in decomp {
        let mut parts = vec![Node::concat(rest.to_vec())];
        if let Some(literal) = literal_remainder(lit.rev()) {
            parts.push(literal);
        }
        new_branches.push(Node::concat(parts));
    }
    suffix.reverse();
    Some(Node::concat(vec![
        Node::alternate(new_branches),
        literal_node_from_chars(&suffix),
    ]))
}

fn literal_parts(node: &Node, dir: Dir) -> (&[Node], &[Node]) {
    let nodes = match node {
        Node::Concatenate(nodes) => nodes.as_slice(),
        _ => slice::from_ref(node),
    };
    let count = (0..nodes.len())
        .take_while(|&k| {
            matches!(
                &nodes[dir.nth(nodes.len(), k)],
                Node::One(_) | Node::Multi(_)
            )
        })
        .count();
    match dir {
        Dir::Forward => nodes.split_at(count),
        Dir::Backward => {
            let (rest, literal) = nodes.split_at(nodes.len() - count);
            (literal, rest)
        }
    }
}

fn literal_chars(nodes: &[Node]) -> impl DoubleEndedIterator<Item = char> + Clone + '_ {
    nodes.iter().flat_map(|node| {
        let (one, len, text) = match node {
            Node::One(ch) => (*ch, 1, ""),
            Node::Multi(text) => ('\0', 0, text.as_str()),
            _ => unreachable!("literal parts contain only literal nodes"),
        };
        once(one).take(len).chain(text.chars())
    })
}

fn literal_remainder(mut chars: impl Iterator<Item = char>) -> Option<Node> {
    let first = chars.next()?;
    Some(match chars.next() {
        None => Node::One(first),
        Some(second) => Node::Multi(once(first).chain(once(second)).chain(chars).collect()),
    })
}

/// Split a branch into its leading literal characters and the remaining node.
#[cfg(test)]
pub(super) fn decompose_leading_literal(node: &Node) -> (Vec<char>, Node) {
    let (literal, rest) = literal_parts(node, Dir::Forward);
    (
        literal_chars(literal).collect(),
        Node::concat(rest.to_vec()),
    )
}

pub(super) fn literal_node_from_chars(chars: &[char]) -> Node {
    if chars.len() == 1 {
        Node::One(chars[0])
    } else {
        Node::Multi(chars.iter().collect())
    }
}

pub(super) fn make_optional(node: Node, kind: LoopKind) -> Node {
    match node_as_unit(&node) {
        Some(unit) => Node::SingleLoop {
            unit,
            min: 0,
            max: 1,
            kind,
        },
        None => Node::Loop {
            child: Box::new(node),
            min: 0,
            max: 1,
            kind,
        },
    }
}

/// Merge a run of adjacent single-char branches (`One`/`Set`/`Notone`) into one Set.
pub(super) fn merge_single_char_branches(branches: &mut Vec<Node>) {
    let mut out: Vec<Node> = Vec::with_capacity(branches.len());
    for node in branches.drain(..) {
        let cc: Option<CharClass> = match &node {
            Node::One(c) => Some(CharClass::single(*c)),
            // `Notone` is intentionally *not* handled here: it yields a negated set,
            // which the guard below never merges, so routing it through `_ => None`
            // produces the identical `out.push(node)` (avoids an equivalent mutant).
            Node::Set(cc) => Some(cc.clone()),
            _ => None,
        };
        match cc {
            // Only merge positive, simple sets (no negation/subtraction); merging
            // negated sets isn't a simple union.
            Some(cc) if !cc.negated && !cc.has_ops() => {
                if let Some(Node::Set(prev)) = out.last_mut()
                    && !prev.negated
                    && !prev.has_ops()
                {
                    prev.items.extend(cc.items);
                    continue;
                }
                out.push(Node::Set(cc));
            }
            _ => out.push(node),
        }
    }
    // Collapse a single-char Set back to One.
    for n in &mut out {
        if let Node::Set(cc) = n
            && let Some(c) = cc.as_single_char()
        {
            *n = Node::One(c);
        }
    }
    *branches = out;
}
