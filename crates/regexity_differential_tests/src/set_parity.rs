//! `RegexSet`, which has its own prefilter and its own dispatch and which no
//! single-pattern case reaches.

use crate::*;

#[test]
fn set_matches_agree_with_regex_set_and_both_front_ends_agree() {
    let mut failures: Vec<String> = Vec::new();
    let (mut checked, mut dual, mut no_oracle, mut hits) = (0usize, 0usize, 0usize, 0usize);

    for case in SET_CASES.iter().chain(build_script_consumers::SET_CASES) {
        let oracle = regex::RegexSet::new(case.patterns).ok();
        if oracle.is_none() {
            no_oracle += 1;
        }

        for h in POOL {
            let ours = (case.builder)(h);
            let theirs_mac = (case.mac)(h);
            dual += 1;
            if ours != theirs_mac {
                failures.push(format!(
                    "set front-end mismatch for {:?} on {h:?}: {ours:?} vs {theirs_mac:?}",
                    case.patterns
                ));
            }
            if !ours.1.is_empty() {
                hits += 1;
            }

            if let Some(re) = &oracle {
                checked += 1;
                let want: Vec<usize> = re.matches(h).iter().collect();
                if ours.1 != want || ours.0 != re.is_match(h) {
                    failures.push(format!(
                        "set oracle mismatch for {:?} on {h:?}\n   regexity: {ours:?}\n   regex   : ({}, {want:?})",
                        case.patterns,
                        re.is_match(h)
                    ));
                }
            }
        }
    }

    eprintln!(
        "set parity: {checked} oracle comparisons, {dual} front-end comparisons, \
         {no_oracle} sets with no oracle, {hits} haystacks with at least one member match"
    );
    assert!(
        failures.is_empty(),
        "{} set parity failure(s):\n\n{}",
        failures.len(),
        failures.join("\n\n")
    );
    assert!(
        checked > 100,
        "too few set oracle comparisons ran: {checked}"
    );
    // A set that never matches anything would compare equal vacuously.
    assert!(hits > 50, "no set ever matched: {hits}");
}
