#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::unreadable_literal,
    clippy::field_reassign_with_default,
    clippy::too_long_first_doc_paragraph,
    clippy::missing_panics_doc,
    reason = "test/bench/example code"
)]
//! Verifies that our generated "sherlock" matchers count exactly the same matches as
//! the `regex` crate over the full haystack — the correctness guard behind the
//! benchmark numbers.

// The shared matcher suite (generated via `regex!`) + registry + haystack.
include!("../../benches/sherlock/suite.rs");

/// FNV-1a over the haystack. Not cryptographic and does not need to be: it
/// exists to notice that the file changed, which no adversary is trying to hide.
fn digest(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Every count in this suite is a fact *about a particular haystack*. Without
/// this, editing `sherlock.txt` -- re-downloading it from Project Gutenberg,
/// say, or normalising its line endings -- silently moves every number in
/// `PERF.md` and every expectation below, and the suite stays green because it
/// only ever compared two engines reading the same changed file.
#[test]
fn the_haystack_is_the_one_the_counts_were_recorded_against() {
    assert_eq!(
        HAYSTACK.len(),
        581_881,
        "the sherlock haystack changed length; the recorded counts and the \
         published benchmark numbers were measured against a different file"
    );
    assert_eq!(
        digest(HAYSTACK.as_bytes()),
        0xad43_cd5b_7f4e_6809,
        "the sherlock haystack changed content at the same length"
    );
}

#[test]
fn counts_match_regex_crate() {
    let mut failures = Vec::new();
    let mut total = 0usize;
    for b in BENCHES {
        let ours = (b.ours)(HAYSTACK);
        let theirs = regex_for(b).find_iter(HAYSTACK).count();
        total += ours;
        if ours != theirs {
            failures.push(format!(
                "`{}` ({}): ours={ours} regex={theirs} (recorded {})",
                b.name, b.pattern, b.recorded
            ));
        }
        // The count column was carried in the table, printed in failure messages
        // and asserted by nobody -- which is how 36 of its 39 numbers came to be
        // wrong (see the note at the top of `benches/suite.rs`). Comparing two
        // engines is not enough on its own: both read the same haystack, so a
        // change to it moves them together and the comparison stays green. The
        // committed count is what makes the haystack part of the contract.
        if ours != b.recorded {
            failures.push(format!(
                "`{}` ({}): ours={ours} but the recorded count is {}",
                b.name, b.pattern, b.recorded
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} count mismatch(es):\n{}",
        failures.len(),
        failures.join("\n")
    );

    // Non-vacuity: an empty registry, or matchers that all found nothing, would
    // otherwise satisfy every assertion above.
    assert!(BENCHES.len() >= 19, "the bench registry has shrunk");
    assert!(total > 0, "every matcher found nothing");
}
