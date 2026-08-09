//! The reduced corpus the mutation-testing runs use.
//!
//! `cargo mutants` cannot afford the full differential suite per mutant, so this
//! is the subset that still kills a useful share of mutations.

use super::harness::*;
use crate::*;

#[test]
fn core_expectations_plus_oracle_and_front_ends() {
    let mut failures = Vec::new();
    let (mut curated, mut dual, mut oracle_cmp) = (0usize, 0usize, 0usize);

    for (spec, ev) in MUTATION_CORE.iter().zip(MUTATION_CORE_EVALS) {
        let beval = ev
            .builder
            .expect("mutation-core patterns must build via RegexBuilder");
        let oracle = if spec.oracle {
            build_oracle(spec.pattern, &spec.opts)
        } else {
            None
        };

        for check in spec.checks {
            let h = check.haystack();
            let ours = beval(h);
            curated += 1;

            // 1) Curated expectation.
            let ok = match check {
                Check::No(_) => !ours.is_match && ours.find.is_none(),
                Check::Yes(_) => ours.is_match,
                Check::Iter(_, spans) => ours.find_iter == *spans,
                Check::Caps(_, caps) => ours.captures.as_deref() == Some(*caps),
            };
            if !ok {
                failures.push(format!(
                    "curated mismatch for {:?} ({:?}) on {h:?}: got {ours:?}",
                    spec.pattern, spec.opts
                ));
            }

            // 2) Front-end agreement.
            if let Some(meval) = ev.mac {
                dual += 1;
                let theirs = meval(h);
                if ours != theirs {
                    failures.push(format!(
                        "front-end mismatch for {:?} ({:?}) on {h:?}\n   builder: {ours:?}\n   macro  : {theirs:?}",
                        spec.pattern, spec.opts
                    ));
                }
            }

            // 3) Oracle agreement on the overall match, where one exists.
            if let Some(re) = &oracle {
                oracle_cmp += 1;
                let theirs = oracle_snap(re, h);
                let known_divergence = has_end_anchor(spec.pattern) && h.ends_with('\n');
                if !(overall_match_eq(&ours, &theirs) || known_divergence) {
                    failures.push(format!(
                        "oracle mismatch for {:?} ({:?}) on {h:?}\n   regexity: {ours:?}\n   regex   : {theirs:?}",
                        spec.pattern, spec.opts
                    ));
                }
            }
        }
    }

    eprintln!(
        "mutation-core: {curated} curated checks, {dual} front-end comparisons, \
         {oracle_cmp} oracle comparisons"
    );
    assert!(
        failures.is_empty(),
        "{} mutation-core failure(s):\n{}",
        failures.len(),
        failures.join("\n")
    );
}
