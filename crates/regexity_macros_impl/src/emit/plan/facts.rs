//! Semantic facts retained before and after reduction.

use crate::ast::{INFINITE, LoopKind, Node};
use crate::dialect::{Dialect, DialectProfile, UnsetBackref, WordCharacters};
use crate::regex_options::RegexOptions;

use super::candidate::BackendDecline;
use super::ir::PlanRequirements;

/// Fully resolved semantic profile used by every operation selector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SemanticProfile {
    pub(crate) dialect: Dialect,
    pub(crate) dialect_profile: DialectProfile,
    pub(crate) bytes: bool,
    pub(crate) right_to_left: bool,
    pub(crate) unicode_word: bool,
    pub(crate) line_terminator: u8,
    pub(crate) unset_backref: UnsetBackref,
}

impl SemanticProfile {
    pub(crate) fn new(profile: DialectProfile, options: RegexOptions, line_terminator: u8) -> Self {
        Self {
            dialect: profile.dialect,
            dialect_profile: profile,
            bytes: options.contains(RegexOptions::BYTES),
            right_to_left: options.contains(RegexOptions::RIGHT_TO_LEFT),
            unicode_word: !options.contains(RegexOptions::NON_UNICODE)
                && profile.word_characters != WordCharacters::Ascii,
            line_terminator,
            unset_backref: profile.unset_backref,
        }
    }
}

/// Facts whose meaning is stable across backend choices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TreeFacts {
    pub(crate) min_chars: u32,
    pub(crate) max_chars: u32,
    pub(crate) max_bytes: usize,
    pub(crate) max_char_bytes: usize,
    pub(crate) max_lookbehind_chars: u32,
    pub(crate) max_lookahead_chars: u32,
    pub(crate) static_capture_count: Option<u32>,
    pub(crate) memo_safe: bool,
    pub(crate) has_atomic: bool,
    pub(crate) has_backreference: bool,
    pub(crate) has_subroutine: bool,
    pub(crate) has_match_start_reset: bool,
    pub(crate) has_lookaround: bool,
    pub(crate) has_alternation: bool,
    pub(crate) prefix_look_assertion: bool,
    pub(crate) suffix_look_assertion: bool,
    pub(crate) one_pass_eligible: bool,
    pub(crate) literal_exact: bool,
    pub(crate) literal_priority: bool,
    pub(crate) ambiguity_exponent: usize,
    pub(crate) has_general_loop_ambiguity: bool,
    pub(crate) has_bounded_partition_ambiguity: bool,
}

impl TreeFacts {
    fn analyze(root: &Node) -> Self {
        let literals = super::super::regex::as_pure_literal_set(root);
        Self::analyze_with_literals(root, literals.as_ref())
    }

    fn analyze_with_literals(
        root: &Node,
        literals: Option<&super::required::RequiredLiteralSet>,
    ) -> Self {
        let (min_chars, max_chars) = root.width();
        let max_char_bytes = root.max_char_bytes();
        let mut facts = Self {
            min_chars,
            max_chars,
            max_bytes: if max_chars == INFINITE {
                usize::MAX
            } else {
                (max_chars as usize).saturating_mul(max_char_bytes)
            },
            max_char_bytes,
            max_lookbehind_chars: root.max_lookbehind(),
            max_lookahead_chars: root.max_lookahead(),
            static_capture_count: root.static_capture_count(),
            memo_safe: root.memo_safe(),
            has_atomic: false,
            has_backreference: false,
            has_subroutine: false,
            has_match_start_reset: false,
            has_lookaround: false,
            has_alternation: false,
            prefix_look_assertion: edge_is_lookaround(root, true),
            suffix_look_assertion: edge_is_lookaround(root, false),
            one_pass_eligible: false,
            literal_exact: false,
            literal_priority: false,
            ambiguity_exponent: super::super::analysis::unbounded_ambiguity_exponent(root),
            has_general_loop_ambiguity: super::super::analysis::has_ambiguous_general_loop(root),
            has_bounded_partition_ambiguity:
                super::super::analysis::has_bounded_partition_ambiguity(root),
        };
        visit(root, &mut facts);
        if let Some(literals) = literals {
            facts.literal_exact = true;
            facts.literal_priority = literals.sequence.original.len() > 1;
        }
        facts.one_pass_eligible = !facts.has_backreference
            && !facts.has_subroutine
            && !facts.has_match_start_reset
            && !facts.has_general_loop_ambiguity
            && facts.ambiguity_exponent == 0;
        facts
    }
}

fn edge_is_lookaround(node: &Node, first: bool) -> bool {
    match node {
        Node::Lookaround { .. } => true,
        Node::Capture { child, .. } | Node::Atomic(child) => edge_is_lookaround(child, first),
        Node::Concatenate(children) if !children.is_empty() => {
            let child = if first {
                &children[0]
            } else {
                &children[children.len() - 1]
            };
            edge_is_lookaround(child, first)
        }
        _ => false,
    }
}

fn visit(node: &Node, facts: &mut TreeFacts) {
    match node {
        Node::Backreference { .. } => facts.has_backreference = true,
        Node::SubroutineCall { .. } => facts.has_subroutine = true,
        Node::MatchStartReset => facts.has_match_start_reset = true,
        Node::Atomic(child) => {
            facts.has_atomic = true;
            visit(child, facts);
        }
        Node::SingleLoop { kind, .. } => facts.has_atomic |= *kind == LoopKind::Atomic,
        Node::Loop { child, kind, .. } => {
            facts.has_atomic |= *kind == LoopKind::Atomic;
            visit(child, facts);
        }
        Node::Capture { child, .. } => visit(child, facts),
        Node::Lookaround { child, .. } => {
            facts.has_lookaround = true;
            visit(child, facts);
        }
        Node::Concatenate(children) => {
            for child in children {
                visit(child, facts);
            }
        }
        Node::Alternate(children) => {
            facts.has_alternation = true;
            for child in children {
                visit(child, facts);
            }
        }
        Node::BackreferenceConditional { yes, no, .. } => {
            facts.has_backreference = true;
            visit(yes, facts);
            visit(no, facts);
        }
        Node::ExpressionConditional { cond, yes, no } => {
            facts.has_lookaround = true;
            visit(cond, facts);
            visit(yes, facts);
            visit(no, facts);
        }
        Node::Empty
        | Node::Nothing
        | Node::One(_)
        | Node::Notone(_)
        | Node::Set(_)
        | Node::Multi(_)
        | Node::Boundary(_)
        | Node::Anchor(_) => {}
    }
}

/// The normalized analysis record consumed by operation selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PatternFacts {
    /// Facts from the parsed tree, before compiler-derived atomicity can obscure
    /// user-authored atomic constructs.
    pub(crate) parsed: TreeFacts,
    /// Facts from the reduced tree that emission actually lowers.
    pub(crate) reduced: TreeFacts,
}

pub(crate) fn simple_literal_tree(node: &Node) -> bool {
    match node {
        Node::One(_) | Node::Multi(_) => true,
        Node::Alternate(children) => children.iter().all(simple_literal_tree),
        _ => false,
    }
}

fn literal_tree_facts(literals: &[String]) -> TreeFacts {
    let mut min_chars = u32::MAX;
    let mut max_chars = 0;
    let mut max_bytes = 0;
    let mut max_char_bytes = 1;
    for literal in literals {
        let chars = literal.chars().count() as u32;
        min_chars = min_chars.min(chars);
        max_chars = max_chars.max(chars);
        max_bytes = max_bytes.max(literal.len());
        max_char_bytes = max_char_bytes.max(literal.chars().map(char::len_utf8).max().unwrap_or(1));
    }
    TreeFacts {
        min_chars,
        max_chars,
        max_bytes,
        max_char_bytes,
        max_lookbehind_chars: 0,
        max_lookahead_chars: 0,
        static_capture_count: Some(0),
        memo_safe: true,
        has_atomic: false,
        has_backreference: false,
        has_subroutine: false,
        has_match_start_reset: false,
        has_lookaround: false,
        has_alternation: literals.len() > 1,
        prefix_look_assertion: false,
        suffix_look_assertion: false,
        one_pass_eligible: true,
        literal_exact: true,
        literal_priority: literals.len() > 1,
        ambiguity_exponent: 0,
        has_general_loop_ambiguity: false,
        has_bounded_partition_ambiguity: false,
    }
}

impl PatternFacts {
    pub(crate) const fn pure_literal(priority: bool, static_capture_count: Option<u32>) -> Self {
        let facts = TreeFacts {
            min_chars: 0,
            max_chars: 0,
            max_bytes: 0,
            max_char_bytes: 1,
            max_lookbehind_chars: 0,
            max_lookahead_chars: 0,
            static_capture_count,
            memo_safe: true,
            has_atomic: false,
            has_backreference: false,
            has_subroutine: false,
            has_match_start_reset: false,
            has_lookaround: false,
            has_alternation: priority,
            prefix_look_assertion: false,
            suffix_look_assertion: false,
            one_pass_eligible: true,
            literal_exact: true,
            literal_priority: priority,
            ambiguity_exponent: 0,
            has_general_loop_ambiguity: false,
            has_bounded_partition_ambiguity: false,
        };
        Self {
            parsed: facts,
            reduced: facts,
        }
    }

    pub(crate) fn matching(parsed: &Node, reduced: &Node) -> Self {
        fn base() -> TreeFacts {
            TreeFacts {
                min_chars: 0,
                max_chars: 0,
                max_bytes: 0,
                max_char_bytes: 1,
                max_lookbehind_chars: 0,
                max_lookahead_chars: 0,
                static_capture_count: None,
                memo_safe: false,
                has_atomic: false,
                has_backreference: false,
                has_subroutine: false,
                has_match_start_reset: false,
                has_lookaround: false,
                has_alternation: false,
                prefix_look_assertion: false,
                suffix_look_assertion: false,
                one_pass_eligible: false,
                literal_exact: false,
                literal_priority: false,
                ambiguity_exponent: 0,
                has_general_loop_ambiguity: false,
                has_bounded_partition_ambiguity: false,
            }
        }

        let mut parsed_facts = base();
        visit(parsed, &mut parsed_facts);
        parsed_facts.static_capture_count = parsed.static_capture_count();
        let mut reduced_facts = base();
        visit(reduced, &mut reduced_facts);
        reduced_facts.static_capture_count = reduced.static_capture_count();
        reduced_facts.max_char_bytes = reduced.max_char_bytes();
        Self {
            parsed: parsed_facts,
            reduced: reduced_facts,
        }
    }

    pub(crate) fn analyze(
        parsed: &Node,
        reduced: &Node,
        required: &super::required::RequiredFacts,
    ) -> Self {
        if let Some(literals) = required.pure_literals.as_ref()
            && simple_literal_tree(parsed)
            && simple_literal_tree(reduced)
        {
            let facts = literal_tree_facts(&literals.sequence.original);
            return Self {
                parsed: facts,
                reduced: facts,
            };
        }
        Self {
            parsed: TreeFacts::analyze(parsed),
            reduced: TreeFacts::analyze_with_literals(reduced, required.pure_literals.as_ref()),
        }
    }

    pub(crate) fn single(root: &Node, required: &super::required::RequiredFacts) -> Self {
        Self::analyze(root, root, required)
    }

    pub(crate) const fn requirements(self, profile: SemanticProfile) -> PlanRequirements {
        PlanRequirements {
            unicode: !profile.bytes && (profile.unicode_word || self.reduced.max_char_bytes > 1),
            branch_priority: self.reduced.has_alternation,
            capture_side_effects: self.reduced.has_backreference
                || self.reduced.has_subroutine
                || self.reduced.has_lookaround,
            resettable_start: self.reduced.has_match_start_reset,
            reverse: profile.right_to_left,
        }
    }

    /// Which construct puts the parsed language outside the DFA backend, or
    /// `None` when none does.
    ///
    /// This intentionally reads `parsed`, not `reduced`: atomicity introduced
    /// by reduction is an implementation proof, while user-authored atomicity
    /// is part of the language and must block DFA lowering.
    ///
    /// A reason rather than a boolean, because selection and forcing need
    /// different halves of the same answer (P7): selection only asks whether
    /// the tier may be offered the pattern at all, while a forced `Dfa` on a
    /// backreference has to report [`BackendDecline::Backreference`] rather
    /// than the cost refusal a bare boolean collapses every structural answer
    /// into.
    ///
    /// The order is the same one [`crate::dfa::nfa`]'s own construction
    /// reports in, so a pattern that carries two of these constructs is named
    /// identically whether the language check or the compile refused it.
    pub(crate) const fn dfa_language_decline(self) -> Option<BackendDecline> {
        if self.parsed.has_backreference {
            Some(BackendDecline::Backreference)
        } else if self.parsed.has_lookaround {
            Some(BackendDecline::Lookaround)
        } else if self.parsed.has_atomic {
            Some(BackendDecline::Atomic)
        } else if self.parsed.has_subroutine {
            Some(BackendDecline::SubroutineCall)
        } else if self.parsed.has_match_start_reset {
            Some(BackendDecline::MatchStartReset)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::SingleUnit;

    fn run(kind: LoopKind) -> Node {
        Node::SingleLoop {
            unit: SingleUnit::One('a'),
            min: 1,
            max: INFINITE,
            kind,
        }
    }

    #[test]
    fn compiler_atomicity_does_not_become_a_dfa_language_blocker() {
        let reduced = run(LoopKind::Atomic);
        let required = super::super::RequiredFacts::analyze(&reduced, false, true);
        let facts = PatternFacts::analyze(&run(LoopKind::Greedy), &reduced, &required);
        assert!(!facts.parsed.has_atomic);
        assert!(facts.reduced.has_atomic);
        assert!(facts.dfa_language_decline().is_none());
    }

    #[test]
    fn user_atomicity_remains_a_pre_reduction_fact() {
        let atomic = run(LoopKind::Atomic);
        let required = super::super::RequiredFacts::analyze(&atomic, false, true);
        assert_eq!(
            PatternFacts::analyze(&atomic, &atomic, &required).dfa_language_decline(),
            Some(BackendDecline::Atomic)
        );
    }

    #[test]
    fn normalized_widths_keep_character_and_byte_units_separate() {
        let root = Node::Multi("éx".into());
        let required = super::super::RequiredFacts::analyze(&root, false, true);
        let facts = PatternFacts::single(&root, &required);
        assert_eq!(facts.reduced.min_chars, 2);
        assert_eq!(facts.reduced.max_chars, 2);
        assert_eq!(facts.reduced.max_char_bytes, 2);
        assert_eq!(facts.reduced.max_bytes, 3);
    }

    #[test]
    fn xor_class_facts_bound_supplementary_repetition_bytes() {
        use crate::char_class::{CharClass, SetOp};

        for (left, right) in [('a', '\u{10000}'), ('\u{10000}', 'a')] {
            let mut class = CharClass::single(left);
            class
                .ops
                .push((SetOp::SymmetricDifference, CharClass::single(right)));
            let root = Node::SingleLoop {
                unit: SingleUnit::Set(class),
                min: 4,
                max: 4,
                kind: LoopKind::Greedy,
            };
            let required = super::super::RequiredFacts::analyze(&root, false, true);
            let facts = PatternFacts::single(&root, &required);
            for tree in [facts.parsed, facts.reduced] {
                assert_eq!(tree.min_chars, 4);
                assert_eq!(tree.max_chars, 4);
                assert_eq!(tree.max_char_bytes, 4);
                assert_eq!(tree.max_bytes, 16);
            }
        }
    }
}
