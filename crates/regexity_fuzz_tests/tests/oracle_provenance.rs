//! The failure report is supposed to be reproducible from itself alone.
//!
//! `REGEXITY_FUZZ_SEED` and `REGEXITY_FUZZ_PATTERNS` reproduce *our* side of a
//! differential comparison. The other side is a dependency: `regex` and
//! `fancy-regex` are the oracles, and a patch release of either can move an
//! answer on a commit that touched nothing. So `Cargo.lock` is tracked and the
//! report names the resolved oracle versions -- and these tests keep both
//! promises true, because a report that has quietly stopped naming them still
//! looks like a complete report.

use regexity_fuzz_tests::external::{Engine, Oracle, RTL_ORACLE, oracle_for};
use regexity_fuzz_tests::{BYTE_CASES, ORACLE_VERSIONS, RTL_CASES, all_cases};
use regexity_macros_impl::dialect::Dialect;

#[test]
fn the_oracle_stamp_names_every_differential_oracle() {
    for oracle in ["regex", "fancy-regex"] {
        assert!(
            ORACLE_VERSIONS.contains(oracle),
            "the oracle stamp should name {oracle}, got {ORACLE_VERSIONS:?}"
        );
    }
}

/// The versions have to be *versions*, not the names alone: `"regex, fancy-regex"`
/// would satisfy the test above while reproducing nothing.
#[test]
fn the_oracle_stamp_carries_resolved_versions() {
    let digits = ORACLE_VERSIONS
        .split(", ")
        .filter(|entry| {
            entry.rsplit(' ').next().is_some_and(|v| {
                v.split('.').count() >= 2 && v.starts_with(|c: char| c.is_ascii_digit())
            })
        })
        .count();
    assert_eq!(
        digits, 2,
        "both oracles should carry a dotted version, got {ORACLE_VERSIONS:?}"
    );
}

/// Every one of the three report shapes, not just the one that happened to be
/// edited: the stamp is worth nothing on the two pools that omit it.
#[test]
fn every_failure_report_prints_the_oracle_versions() {
    let reports = [
        all_cases()[0].describe("haystack"),
        BYTE_CASES[0].describe(b"haystack"),
        RTL_CASES[0].describe("haystack"),
    ];
    for report in reports {
        assert!(
            report.contains(ORACLE_VERSIONS),
            "a failure report should carry the oracle versions, got {report}"
        );
        assert!(
            report.contains("REGEXITY_FUZZ_SEED="),
            "a failure report should stay reproducible on our side too, got {report}"
        );
    }
}

/// Every dialect in the roster, in the order [`roster_index`] assigns.
const ALL_DIALECTS: &[Dialect] = &[
    Dialect::Rust,
    Dialect::Go,
    Dialect::DotNet,
    Dialect::Pcre,
    Dialect::JavaScript,
    Dialect::Python,
    Dialect::Java,
];

/// Exhaustive on purpose, and paired with [`ALL_DIALECTS`] on purpose.
///
/// This is the whole enforcement mechanism. A new `Dialect` variant fails to
/// compile here, and the obvious repair -- adding an arm -- then fails
/// `the_dialect_roster_is_complete` until the variant is also in the roster, at
/// which point `every_dialect_declares_what_oracles_it` demands that somebody
/// say what checks it. There is no path from "add a dialect" to a green suite
/// that does not pass through declaring its oracle.
fn roster_index(dialect: Dialect) -> usize {
    match dialect {
        Dialect::Rust => 0,
        Dialect::Go => 1,
        Dialect::DotNet => 2,
        Dialect::Pcre => 3,
        Dialect::JavaScript => 4,
        Dialect::Python => 5,
        Dialect::Java => 6,
        other => unreachable!("dialect {other:?} is missing from the oracle roster"),
    }
}

#[test]
fn the_dialect_roster_is_complete() {
    for (i, dialect) in ALL_DIALECTS.iter().enumerate() {
        assert_eq!(
            roster_index(*dialect),
            i,
            "ALL_DIALECTS and roster_index disagree at {i}; a dialect was added \
             to one and not the other"
        );
    }
}

/// Every dialect must say what differentially checks it -- including the two
/// whose honest answer is "not the engine you think".
#[test]
fn every_dialect_declares_what_oracles_it() {
    for dialect in ALL_DIALECTS {
        let name = format!("{dialect:?}");
        assert!(
            oracle_for(&name).is_some(),
            "dialect {name} declares no oracle provenance; add an arm to \
             `external::oracle_for`, even if the arm says there is nothing"
        );
    }
}

/// The backtracking pool's oracle is not PCRE, and the code has to say so.
///
/// This is the item's cheaper half made structural. `Dialect::Pcre` is the
/// default in `coverage_tests` and carries possessive quantifiers and
/// conditionals, but `external.rs` drives Node, `CPython`, .NET and Java only:
/// `fancy-regex` stands in, and it is a third-party Rust backtracker rather than
/// PCRE. Anyone reading a `Pcre` disagreement needs that fact before they act on
/// it, so it is a value in the failure report rather than a comment.
#[test]
fn the_backtracking_dialect_records_that_its_oracle_is_a_stand_in() {
    let oracle = oracle_for("Pcre").expect("Pcre declares an oracle");
    assert!(
        matches!(oracle, Oracle::StandIn { .. }),
        "Pcre is claimed to be oracled by {oracle:?}; if a real PCRE oracle has \
         joined external.rs this test should be deleted, and if not, the \
         substitution must stay visible"
    );
    if let Oracle::StandIn { crate_name, why } = oracle {
        assert_eq!(crate_name, "fancy-regex");
        assert!(
            why.contains("not PCRE"),
            "the stand-in note should say what it is standing in for, got {why:?}"
        );
    }
    for engine in [Engine::Node, Engine::Python, Engine::DotNet, Engine::Java] {
        assert_ne!(
            oracle,
            Oracle::Subprocess(engine),
            "no subprocess oracle speaks PCRE"
        );
    }
}

/// The right-to-left pool has no external oracle at all, and says so in the same
/// vocabulary.
#[test]
fn the_right_to_left_pool_records_that_it_has_no_oracle() {
    assert!(
        matches!(RTL_ORACLE, Oracle::Unoracled { .. }),
        "the right-to-left pool has acquired an oracle: {RTL_ORACLE:?}"
    );
    if let Oracle::Unoracled { why } = RTL_ORACLE {
        assert!(
            why.contains("right-to-left"),
            "the note should say why nothing can oracle it, got {why:?}"
        );
    }
}

/// Every compiled case names a dialect whose provenance is declared.
///
/// `Case::dialect` is a string, so nothing stops a pool being added with a name
/// `oracle_for` has never heard of; this is what notices.
#[test]
fn every_compiled_case_names_a_dialect_with_declared_provenance() {
    let mut seen: Vec<&str> = Vec::new();
    for case in all_cases() {
        assert!(
            oracle_for(case.dialect).is_some(),
            "case {:?} is compiled in dialect {} which declares no oracle",
            case.pattern,
            case.dialect
        );
        if !seen.contains(&case.dialect) {
            seen.push(case.dialect);
        }
    }
    assert!(
        seen.contains(&"Pcre"),
        "the backtracking pool should still be in `all_cases()`, saw {seen:?}"
    );
}

/// The provenance has to reach the *report*, not just the table.
///
/// The stamp above is only useful where a failure is read, and all three report
/// shapes are separate format strings that have drifted apart before.
#[test]
fn every_failure_report_names_its_oracle_provenance() {
    let cases = all_cases();
    let pcre = cases
        .iter()
        .find(|c| c.dialect == "Pcre")
        .expect("the backtracking pool is compiled");
    let report = pcre.describe("haystack");
    assert!(
        report.contains("a stand-in"),
        "a Pcre failure report should say its oracle is a stand-in, got {report}"
    );
    assert!(
        report.contains("dialect=Pcre"),
        "a failure report should name its dialect, got {report}"
    );

    let rtl = RTL_CASES[0].describe("haystack");
    assert!(
        rtl.contains("no external oracle"),
        "a right-to-left failure report should say nothing oracles it, got {rtl}"
    );

    let bytes = BYTE_CASES[0].describe(b"haystack");
    assert!(
        bytes.contains("regex::bytes"),
        "a byte-mode failure report should name its oracle, got {bytes}"
    );
}
