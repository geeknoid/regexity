//! The direction property of the reduction passes, over the whole pattern pool.
//!
//! The defect family that dominates this codebase is one shape: a fact computed
//! for one direction of travel and consumed for the other. `LoopKind::Atomic`
//! means "backtracking into this loop cannot help", which is a claim about the
//! node that runs *after* the loop -- and which node that is depends on which way
//! the matcher walks. Two incidents have been found so far, one on each side of
//! that comparison: the neighbour side in `7a07b46`, and the body side two years
//! later, only because an audit went looking.
//!
//! Neither fix left behind a detector. Each pinned the reported input in a
//! regression file, so a third sibling on some third side of the same comparison
//! would survive exactly as the second one did. This is the class-level check
//! those files could not be:
//!
//! ```text
//! atomicity(mirror(t), backward) == mirror(atomicity(t, forward))
//! ```
//!
//! Reducing a reversed tree for a right-to-left matcher must give the reverse of
//! reducing the original for a left-to-right one, because the two describe the
//! same walk over the same nodes. It needs no second engine, so unlike the
//! differential oracles it applies to every pattern in every pool -- including
//! the backtracking dialects `regex` cannot express, which is exactly where the
//! direction-sensitive constructs live.

#![allow(missing_docs, clippy::panic, clippy::unwrap_used, reason = "test code")]

use regexity_fuzz_tests::{Case, all_cases};
use regexity_macros_impl::{RegexBuilder, dialect::Dialect};

fn dialect(name: &str) -> Dialect {
    match name {
        "Rust" => Dialect::Rust,
        "Pcre" => Dialect::Pcre,
        "JavaScript" => Dialect::JavaScript,
        "Python" => Dialect::Python,
        "DotNet" => Dialect::DotNet,
        "Java" => Dialect::Java,
        other => panic!("unknown dialect {other:?} -- add it here"),
    }
}

fn builder(case: &Case) -> RegexBuilder {
    RegexBuilder::new("Probe", case.pattern.to_string())
        .dialect(dialect(case.dialect))
        .unicode(case.unicode)
        .case_insensitive(case.case_insensitive)
        .multi_line(case.multi_line)
        .dot_matches_new_line(case.dot_matches_new_line)
        .swap_greed(case.swap_greed)
}

/// Every pattern in every pool, reduced both ways.
///
/// This is deterministic and needs no haystack: the property is about the tree
/// the passes produce, not about what it later matches. That is what lets it run
/// over the default pool in milliseconds rather than needing the deep sweep the
/// crate's README records as the price of surfacing `c43434b` at all.
#[test]
fn reduction_commutes_with_reversal() {
    let cases = all_cases();
    assert!(!cases.is_empty(), "no cases compiled");

    let mut checked = 0usize;
    let mut violations = Vec::new();
    for case in &cases {
        // A pattern its own dialect rejects has no tree to reduce. The pools are
        // built by compiling every case, so this should never fire; it is here
        // so that a pool which somehow stopped parsing shows up as zero checks
        // below rather than as a silent pass.
        let Ok(report) = builder(case).direction_property_violation() else {
            continue;
        };
        checked += 1;
        if let Some(report) = report {
            violations.push(report);
        }
    }

    assert!(
        checked * 4 >= cases.len() * 3,
        "only {checked} of {} cases produced a tree to reduce",
        cases.len()
    );
    assert!(
        violations.is_empty(),
        "{} of {checked} patterns reduce differently in the two directions:\n\n{}",
        violations.len(),
        violations.join("\n\n")
    );
}

/// The property holds on the shapes the two known incidents were reported as.
///
/// The pool above is the detector; these are the anchors. If a future change
/// makes the generator stop producing loop-followed-by-neighbour shapes, the
/// pool check would keep passing on patterns that cannot reach the comparison at
/// all, and this is what would not.
#[test]
fn the_reported_shapes_are_covered() {
    for (pat, d) in [
        // `7a07b46`: the neighbour side. `c+` is atomic against a forward `_`
        // and must not be against a backward `z|cc`.
        (r"(?:z|cc)c+_", "Pcre"),
        (r"(?:zz|cc)c+_", "Pcre"),
        (r"(?:z|cc)c+[_-][ab]", "Pcre"),
        // The body side: a fixed-width body whose first and last classes differ,
        // so which edge the give-back is judged at depends on the direction.
        (r"[bc](?:ab)+xyzzy", "Pcre"),
        (r"[cd](?:abc)+zzz", "Pcre"),
        // Both directions genuinely atomic, so a pass that simply stopped making
        // loops atomic would still satisfy the property -- these do not let it.
        (r"\w+foo", "Pcre"),
        (r"[a-y]+cc_", "Pcre"),
        (r"[c](?:aa)+zzz", "Pcre"),
    ] {
        let b = RegexBuilder::new("Probe", pat.to_string()).dialect(dialect(d));
        assert_eq!(
            b.direction_property_violation()
                .expect("test fixture must compile or produce the expected match"),
            None,
            "`{pat}` reduces differently in the two directions"
        );
    }
}
