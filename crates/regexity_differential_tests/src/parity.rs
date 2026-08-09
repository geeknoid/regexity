//! The `str`-haystack parity corpus: every pattern built through both
//! front-ends and, where the `regex` crate can express it, checked against that
//! oracle too.

use super::harness::*;
use crate::*;

#[test]
fn regexity_agrees_with_regex_and_both_front_ends_agree() {
    let mut failures: Vec<String> = Vec::new();
    let mut checked = 0usize;
    let mut dual = 0usize; // builder-vs-macro comparisons
    let mut superset_skipped = 0usize; // regex can't build it; regexity is a superset
    let mut known_divergence = 0usize; // $/\Z trailing-terminator (.NET semantics)
    // A widened `Snap` that is never non-trivially populated would compare
    // equal for the wrong reason, so count the observations that actually
    // rewrote or split something.
    let mut rewrote = 0usize;
    let mut split_apart = 0usize;
    let mut read_caps = 0usize;

    for (case, ev) in DIFF_CASES.iter().zip(PARITY_EVALS) {
        let beval = ev
            .builder
            .expect("parity patterns must build via RegexBuilder");
        let oracle = build_oracle(case.pattern, &case.opts);
        if oracle.is_none() {
            superset_skipped += 1;
        }
        let has_dollar = has_end_anchor(case.pattern);

        for h in case.haystacks.iter().chain(POOL.iter()) {
            let ours = beval(h);

            // 1) The two front-ends must agree.
            if let Some(meval) = ev.mac {
                let theirs = meval(h);
                dual += 1;
                if ours != theirs {
                    failures.push(format!(
                        "front-end mismatch for {:?} ({:?}) on {h:?}\n   builder: {ours:?}\n   macro  : {theirs:?}",
                        case.pattern, case.opts
                    ));
                }
            }

            // 2) Both must agree with the oracle, where one exists.
            if ours.replace_all != *h {
                rewrote += 1;
            }
            if ours.split.len() > 1 {
                split_apart += 1;
            }
            if ours.captures_read.is_some() {
                read_caps += 1;
            }

            if let Some(re) = &oracle {
                let theirs = oracle_snap(re, h);
                if ours == theirs {
                    checked += 1;
                    continue;
                }
                if has_dollar && h.ends_with('\n') {
                    known_divergence += 1;
                    continue;
                }
                failures.push(format!(
                    "oracle mismatch for {:?} ({:?}) on {h:?}\n   regexity: {ours:?}\n   regex   : {theirs:?}",
                    case.pattern, case.opts
                ));
            }
        }
    }

    eprintln!(
        "parity: {checked} oracle comparisons identical, {dual} front-end \
         comparisons, {known_divergence} known $/\\Z divergences, \
         {superset_skipped} regexity-superset patterns (no oracle); \
         {rewrote} rewrote, {split_apart} split, {read_caps} read captures"
    );
    // These are the surfaces this harness gained; if they stop being reached
    // the comparisons above start passing vacuously.
    assert!(rewrote > 500, "replace was barely exercised: {rewrote}");
    assert!(
        split_apart > 500,
        "split was barely exercised: {split_apart}"
    );
    assert!(
        read_caps > 500,
        "captures_read was barely exercised: {read_caps}"
    );
    assert!(
        failures.is_empty(),
        "{} parity failure(s):\n\n{}",
        failures.len(),
        failures.join("\n\n")
    );
    assert!(checked > 1000, "too few oracle comparisons ran: {checked}");
    assert!(dual > 1000, "too few front-end comparisons ran: {dual}");
}
