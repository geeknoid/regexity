//! Tests for the `RegexSet` literal classification.
//!
//! Pins the exact return values of these helpers; see the module doc on the
//! parent for why the differential corpus cannot.

use crate::ast::Node;
use crate::emit::set::set_literal_info;
use crate::emit::*;

use super::support::*;

#[test]
fn set_literal_info_classifies_pure_leading_and_always_components() {
    // Facts re-derived from each component's own root, as `emit_regex_set` does.
    let comp = |root: Node, rtl: bool, cap: u32| SetComponent {
        ctx: set_ctx("SC", rtl, cap).rooted(&root),
        root,
    };
    let alt = || Node::Alternate(vec![Node::Multi("foo".into()), Node::Multi("bar".into())]);

    // Pure: LTR, capture-free literal alternation -> presence is a match.
    let p = set_literal_info(&[comp(alt(), false, 0)]);
    assert_eq!(p.plans[0].presence.backend, PlanBackend::SetPrefilter);
    assert_eq!(p.plans[0].verification.backend, PlanBackend::SetPrefilter);
    assert_eq!(p.needles, vec!["foo".to_string(), "bar".to_string()]);
    assert_eq!(p.needle_pattern, vec![0, 0]);
    assert!(!p.case_insensitive);

    // With captures the pure gate fails -> classified as Leading (pins the
    // `!right_to_left && capture_count == 0` guard: `&&`->`||`, `==`->`!=`).
    let q = set_literal_info(&[comp(alt(), false, 1)]);
    assert_eq!(q.plans[0].presence.backend, PlanBackend::SetPrefilter);
    assert_eq!(q.plans[0].verification.backend, PlanBackend::Cps);
    assert_eq!(q.needles, vec!["foo".to_string(), "bar".to_string()]);

    // An empty-string literal fails the pure emptiness filter -> Always (pins the
    // `!lits.is_empty() && all(!s.is_empty())` filter: `&&`->`||`, both `!`s).
    let r = set_literal_info(&[comp(Node::Multi(String::new()), false, 0)]);
    assert_eq!(r.plans[0].presence.backend, PlanBackend::Cps);
    assert!(r.needles.is_empty());

    // Leading via StartOpt::Literal: "foo" prefix then a class (not a pure literal).
    let l1_root = Node::Concatenate(vec![
        Node::Multi("foo".into()),
        Node::Set(cc(false, vec![range('a', 'z')])),
    ]);
    let l1 = set_literal_info(&[comp(l1_root, false, 0)]);
    assert_eq!(l1.plans[0].presence.backend, PlanBackend::SetPrefilter);
    assert_eq!(l1.plans[0].verification.backend, PlanBackend::Cps);
    assert_eq!(l1.needles, vec!["foo".to_string()]);
    assert!(!l1.case_insensitive);

    // Leading via StartOpt::Literals with ci = true: folded `[Aa][Bb]` prefix then a
    // class (pins the `Literals` arm, its `!s.is_empty()` guard, and `|=` on ci).
    let l2_root = Node::Concatenate(vec![
        Node::Set(cc(false, vec![range('A', 'A'), range('a', 'a')])),
        Node::Set(cc(false, vec![range('B', 'B'), range('b', 'b')])),
        Node::Set(cc(false, vec![range('a', 'z')])),
    ]);
    let l2 = set_literal_info(&[comp(l2_root, false, 0)]);
    assert_eq!(l2.plans[0].presence.backend, PlanBackend::SetPrefilter);
    assert_eq!(l2.plans[0].verification.backend, PlanBackend::Cps);
    assert_eq!(l2.needles, vec!["ab".to_string()]);
    assert_eq!(l2.needle_pattern, vec![0]);
    assert!(l2.case_insensitive);
}
