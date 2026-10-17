//! Deciding whether two positions in a pattern can ever match the same
//! character, which is what makes a loop safe to fix atomically.

use crate::ast::{Node, SingleUnit};
use crate::char_class::{Builtin, CharClass, ClassItem};
use crate::dir::Dir;
use crate::follow::Follow;

use super::node_facts::min_length;

pub(crate) fn unit_to_class(unit: &SingleUnit) -> CharClass {
    match unit {
        SingleUnit::One(c) => CharClass::single(*c),
        SingleUnit::Notone(c) => {
            let mut cc = CharClass::single(*c);
            cc.negated = true;
            cc
        }
        SingleUnit::Set(cc) => cc.clone(),
    }
}

/// A single `CharClass` that is a superset of the characters `node` can present at
/// the edge facing the give-back boundary: its first character going forward, its
/// last going backward. `None` if it cannot be determined as a single class.
///
/// The direction is a parameter rather than an assumption because the caller's other
/// side, [`adjacent_required_set`], is direction-aware: comparing a forward-only body
/// edge against a backward neighbour edge compares two unrelated quantities and can
/// report "disjoint" when the true edges overlap.
pub(super) fn node_edge_class(node: &Node, dir: Dir) -> Option<CharClass> {
    match node {
        Node::One(c) => Some(CharClass::single(*c)),
        Node::Notone(c) => {
            let mut cc = CharClass::single(*c);
            cc.negated = true;
            Some(cc)
        }
        Node::Set(cc) => Some(cc.clone()),
        Node::Multi(s) => dir
            .select(s.chars().next(), s.chars().next_back())
            .map(CharClass::single),
        Node::SingleLoop { unit, .. } => Some(unit_to_class(unit)),
        Node::Loop { child, .. } | Node::Capture { child, .. } | Node::Atomic(child) => {
            node_edge_class(child, dir)
        }
        Node::Concatenate(v) => {
            let edge = dir.edge(v)?;
            // A nullable edge element means the neighbouring element may also present
            // the edge character, so a single class would not be sound.
            if min_length(edge) == 0 {
                return None;
            }
            node_edge_class(edge, dir)
        }
        _ => None,
    }
}

/// True if `content` is provably disjoint from every character the following
/// expression could match at the position right after the loop.
///
/// Each level of `follow` is in tree order; `dir` selects the direction of
/// execution, so a level is walked back to front when the matcher runs backwards.
/// Taking the caller's slices as they stand, rather than a pre-reversed list of
/// references, keeps this off the allocator: the common case reads only the first
/// neighbour before returning, so materializing the rest was pure waste.
pub(super) fn content_disjoint_from_following(
    content: &CharClass,
    follow: &Follow<'_>,
    dir: Dir,
) -> bool {
    for node in follow.nodes(dir) {
        match adjacent_required_set(node, dir) {
            FirstSet::Nullable(set) => {
                if let Some(set) = set
                    && !classes_disjoint(content, &set)
                {
                    return false;
                }
            }
            FirstSet::Required(Some(set)) => return classes_disjoint(content, &set),
            FirstSet::Required(None) | FirstSet::Unknown => return false,
        }
    }
    // Nothing required follows anywhere out to the end of the pattern; true
    // end-of-match loops are handled separately, so do not atomicize on this basis.
    false
}

#[cfg_attr(test, derive(Debug))]
pub(crate) enum FirstSet {
    /// The node always consumes >=1 char; `Some` gives its first-char set.
    Required(Option<CharClass>),
    /// The node may match empty; `Some` gives the first-char set when it does consume.
    Nullable(Option<CharClass>),
    /// Could not analyze.
    Unknown,
}

/// The set of characters a node could match at its first position.
/// The set of characters `node` can present at the edge facing the loop: its first
/// character going forward, its last going backward.
pub(crate) fn adjacent_required_set(node: &Node, dir: Dir) -> FirstSet {
    match node {
        Node::One(c) => FirstSet::Required(Some(CharClass::single(*c))),
        Node::Notone(c) => {
            let mut cc = CharClass::single(*c);
            cc.negated = true;
            FirstSet::Required(Some(cc))
        }
        Node::Set(cc) => FirstSet::Required(Some(cc.clone())),
        Node::Multi(s) => {
            let ch = dir.select(s.chars().next(), s.chars().next_back());
            FirstSet::Required(ch.map(CharClass::single))
        }
        Node::SingleLoop { unit, min, .. } => {
            let set = Some(unit_to_class(unit));
            if *min == 0 {
                FirstSet::Nullable(set)
            } else {
                FirstSet::Required(set)
            }
        }
        Node::Empty => FirstSet::Nullable(None),
        Node::Anchor(_) | Node::Boundary(_) | Node::Lookaround { .. } => FirstSet::Nullable(None),
        Node::Capture { child, .. } | Node::Atomic(child) => adjacent_required_set(child, dir),
        Node::Concatenate(v) => {
            let mut classes: Option<CharClass> = None;
            for k in 0..v.len() {
                let (next, required) = match adjacent_required_set(&v[dir.nth(v.len(), k)], dir) {
                    FirstSet::Nullable(None) => continue,
                    FirstSet::Nullable(Some(set)) => (set, false),
                    FirstSet::Required(Some(set)) => (set, true),
                    answer => return answer,
                };
                // Every nullable consuming edge can be skipped, exposing the next
                // child's edge. Include them all before deciding disjointness.
                if let Some(classes) = &mut classes {
                    if classes.negated || classes.has_ops() || next.negated || next.has_ops() {
                        return FirstSet::Unknown;
                    }
                    classes.union_with(next);
                } else {
                    classes = Some(next);
                }
                if required {
                    return FirstSet::Required(classes);
                }
            }
            FirstSet::Nullable(classes)
        }
        // Everything else is `Unknown` — never safe to atomicize past.
        _ => FirstSet::Unknown,
    }
}

/// Whether two character classes are provably disjoint.
pub(crate) fn classes_disjoint(a: &CharClass, b: &CharClass) -> bool {
    // Outer negation must preserve complementarity: [^\d] and \D are
    // identical, not disjoint, while [^\d] and [^\D] remain complementary.
    if let (Some(ba), Some(bb)) = (single_builtin(a), single_builtin(b))
        && ((a.negated == b.negated && are_complementary(&ba, &bb))
            || (a.negated != b.negated && ba == bb))
    {
        return true;
    }
    // Both "simple" (positive, only literal ranges, no subtraction): test range overlap.
    if let (Some(ra), Some(rb)) = (simple_ranges(a), simple_ranges(b)) {
        return !ranges_overlap(&ra, &rb);
    }
    // A simple ASCII range set vs a builtin whose membership we can evaluate
    // exactly at compile time. The ASCII bound is about compile cost rather than
    // semantics: it caps this proof at 128 membership checks instead of walking a
    // potentially million-scalar Unicode range during reduction.
    if let (Some(ranges), Some(bb)) = (simple_ranges(a), single_builtin(b))
        && !b.negated
        && builtin_membership_exact_for(&bb, '\0')
        && ranges.iter().all(|(_, hi)| hi.is_ascii())
    {
        return ranges
            .iter()
            .all(|&(lo, hi)| (lo..=hi).all(|c| !crate::char_class::builtin_contains(&bb, c)));
    }
    if let (Some(ranges), Some(ba)) = (simple_ranges(b), single_builtin(a))
        && !a.negated
        && builtin_membership_exact_for(&ba, '\0')
        && ranges.iter().all(|(_, hi)| hi.is_ascii())
    {
        return ranges
            .iter()
            .all(|&(lo, hi)| (lo..=hi).all(|c| !crate::char_class::builtin_contains(&ba, c)));
    }
    // A negated single char `[^x]` is disjoint from a positive literal `y` iff x == y.
    if let (Some(x), Some(y)) = (negated_single(a), single_literal(b)) {
        return x == y;
    }
    if let (Some(x), Some(y)) = (negated_single(b), single_literal(a)) {
        return x == y;
    }
    false
}

/// Whether the compile-time `builtin_contains(b, c)` exactly equals the runtime
/// membership test for `c`.
///
/// It now does for every character, not just ASCII: `\d`, `\w`, `\s` and their
/// dialect variants are the runtime's own predicates, shared by `#[path]`
/// through `general_category` rather than reimplemented, and a `\p{...}` name
/// resolves to the same category mask tested against the same table.
/// `char_class::tests::runtime_agreement` checks that exhaustively over every
/// scalar value, which is what makes widening this window safe rather than
/// hopeful -- an under-reporting membership test here would report two classes
/// disjoint when they are not, and silently drop a match.
///
/// A case-folded built-in stays outside the window. Its closure is computed at
/// match time from the fold orbits, and while the two halves are meant to agree
/// exactly, that agreement is a property of the folding tables rather than of
/// this one.
pub(crate) fn builtin_membership_exact_for(b: &Builtin, _c: char) -> bool {
    !matches!(b, Builtin::CaseFolded { .. })
}

/// If `cc` is a negated single character `[^x]`, return `x`.
pub(super) fn negated_single(cc: &CharClass) -> Option<char> {
    if !cc.negated || cc.has_ops() || cc.items.len() != 1 {
        return None;
    }
    match &cc.items[0] {
        ClassItem::Range(lo, hi) if lo == hi => Some(*lo),
        _ => None,
    }
}

pub(super) fn single_builtin(cc: &CharClass) -> Option<Builtin> {
    if cc.has_ops() || cc.items.len() != 1 {
        return None;
    }
    match &cc.items[0] {
        ClassItem::Builtin(b) => Some(b.clone()),
        _ => None,
    }
}

pub(super) fn single_literal(cc: &CharClass) -> Option<char> {
    if cc.negated {
        return None;
    }
    cc.as_single_char()
}

pub(super) fn are_complementary(a: &Builtin, b: &Builtin) -> bool {
    use Builtin::{
        AsciiDigit, AsciiNotDigit, AsciiNotSpace, AsciiNotWord, AsciiSpace, AsciiWord, CaseFolded,
        CategoryMask, CharRanges, Digit, DotNetNotWord, DotNetWord, NotCategoryMask, NotCharRanges,
        NotDigit, NotSpace, NotUnicodeCategory, NotWord, PythonNotSpace, PythonNotWord, PythonSpace,
        PythonWord, Space, UnicodeCategory, Word,
    };
    match (a, b) {
        (Digit, NotDigit)
        | (NotDigit, Digit)
        | (Word, NotWord)
        | (NotWord, Word)
        | (Space, NotSpace)
        | (NotSpace, Space)
        | (AsciiDigit, AsciiNotDigit)
        | (AsciiNotDigit, AsciiDigit)
        | (AsciiWord, AsciiNotWord)
        | (AsciiNotWord, AsciiWord)
        | (AsciiSpace, AsciiNotSpace)
        | (AsciiNotSpace, AsciiSpace)
        | (PythonWord, PythonNotWord)
        | (PythonNotWord, PythonWord)
        | (PythonSpace, PythonNotSpace)
        | (PythonNotSpace, PythonSpace)
        | (DotNetWord, DotNetNotWord)
        | (DotNetNotWord, DotNetWord) => true,
        (UnicodeCategory(a), NotUnicodeCategory(b))
        | (NotUnicodeCategory(a), UnicodeCategory(b)) => a == b,
        (CategoryMask(a), NotCategoryMask(b)) | (NotCategoryMask(a), CategoryMask(b)) => a == b,
        (CharRanges(a), NotCharRanges(b)) | (NotCharRanges(a), CharRanges(b)) => a == b,
        (
            CaseFolded {
                inner: a,
                ascii: ascii_a,
                negated: negated_a,
            },
            CaseFolded {
                inner: b,
                ascii: ascii_b,
                negated: negated_b,
            },
        ) => a == b && ascii_a == ascii_b && negated_a != negated_b,
        _ => false,
    }
}

/// If a class is positive with only literal ranges (no builtins/subtraction),
/// return its ranges.
pub(super) fn simple_ranges(cc: &CharClass) -> Option<Vec<(char, char)>> {
    if cc.negated || cc.has_ops() {
        return None;
    }
    let mut ranges = Vec::with_capacity(cc.items.len());
    for item in &cc.items {
        match item {
            ClassItem::Range(lo, hi) => ranges.push((*lo, *hi)),
            ClassItem::Builtin(_) => return None,
        }
    }
    Some(ranges)
}

/// Whether every character `node` can consume is one that `content` contains.
///
/// Conservative: any construct whose character set cannot be read off the tree
/// answers `false`, which only costs an atomicity opportunity. Zero-width nodes
/// consume nothing and so impose no requirement.
pub(crate) fn node_chars_within(node: &Node, content: &CharClass) -> bool {
    match node {
        Node::Empty
        | Node::Nothing
        | Node::Anchor(_)
        | Node::Boundary(_)
        | Node::Lookaround { .. } => true,

        Node::One(c) => content.contains(*c),
        Node::Multi(s) => s.chars().all(|c| content.contains(c)),
        Node::Set(cc) => class_within(cc, content),
        Node::SingleLoop { unit, .. } => class_within(&unit_to_class(unit), content),

        Node::Loop { child, .. } | Node::Capture { child, .. } | Node::Atomic(child) => {
            node_chars_within(child, content)
        }
        Node::Concatenate(v) | Node::Alternate(v) => {
            v.iter().all(|c| node_chars_within(c, content))
        }

        // `Notone` spans everything but one character, a backreference's text is
        // not known until match time, and a conditional's shape is not worth
        // walking for this.
        _ => false,
    }
}

/// Whether `inner` is a subset of `outer`, decided only for classes simple
/// enough to compare as plain ranges. Anything else answers `false`.
fn class_within(inner: &CharClass, outer: &CharClass) -> bool {
    let (Some(i), Some(o)) = (simple_ranges(inner), simple_ranges(outer)) else {
        return false;
    };
    i.iter()
        .all(|&(lo, hi)| o.iter().any(|&(olo, ohi)| olo <= lo && hi <= ohi))
}

pub(super) fn ranges_overlap(a: &[(char, char)], b: &[(char, char)]) -> bool {
    for &(alo, ahi) in a {
        for &(blo, bhi) in b {
            if alo <= bhi && blo <= ahi {
                return true;
            }
        }
    }
    false
}
