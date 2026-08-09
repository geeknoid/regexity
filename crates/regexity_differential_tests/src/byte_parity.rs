//! The byte-haystack half of the parity corpus.
//!
//! `bytes` mode has its own emitters for every operation the `str` mode has —
//! backreference comparison, the `Replacer` impls, the reverse steps — and
//! before this existed they were checked only by tests written by whoever wrote
//! the emitters, which is precisely the failure mode differential testing is
//! for.

use std::str;

use super::harness::*;
use crate::*;

/// Haystacks that are *not* valid UTF-8, which is the whole reason byte mode
/// exists and which [`POOL`] cannot express.
static BYTE_POOL: &[&[u8]] = &[
    b"\xff\xfe",
    b"abc\xff",
    b"\x89PNG\r\n\x1a\n",
    b"a\x80b",
    b"\xc3", // a truncated 2-byte sequence
];

#[test]
fn byte_mode_agrees_with_regex_bytes_and_both_front_ends_agree() {
    let mut failures: Vec<String> = Vec::new();
    let (mut checked, mut dual, mut inexpressible) = (0usize, 0usize, 0usize);
    let mut known_divergence = 0usize;
    let mut non_utf8 = 0usize;

    for (case, ev) in DIFF_CASES.iter().zip(BYTE_PARITY_EVALS) {
        let Some(beval) = ev.builder else {
            inexpressible += 1;
            continue;
        };
        let oracle = build_byte_oracle(case.pattern, &case.opts);
        let has_dollar = has_end_anchor(case.pattern);

        let own = case
            .haystacks
            .iter()
            .chain(POOL.iter())
            .map(|h| h.as_bytes());
        for h in own.chain(BYTE_POOL.iter().copied()) {
            let ours = beval(h);

            if let Some(meval) = ev.mac {
                dual += 1;
                let theirs = meval(h);
                if ours != theirs {
                    failures.push(format!(
                        "byte front-end mismatch for {:?} on {h:?}\n   builder: {ours:?}\n   macro  : {theirs:?}",
                        case.pattern
                    ));
                }
            }

            if str::from_utf8(h).is_err() {
                non_utf8 += 1;
            }

            if let Some(re) = &oracle {
                let theirs = byte_oracle_snap(re, h);
                if ours == theirs {
                    checked += 1;
                    continue;
                }
                if has_dollar && h.ends_with(b"\n") {
                    known_divergence += 1;
                    continue;
                }
                failures.push(format!(
                    "byte oracle mismatch for {:?} on {h:?}\n   regexity: {ours:?}\n   regex   : {theirs:?}",
                    case.pattern
                ));
            }
        }
    }

    eprintln!(
        "byte parity: {checked} oracle comparisons identical, {dual} front-end \
         comparisons, {known_divergence} known $/\\Z divergences, \
         {inexpressible} patterns not byte-expressible, \
         {non_utf8} non-UTF-8 haystacks"
    );
    assert!(
        failures.is_empty(),
        "{} byte parity failure(s):\n\n{}",
        failures.len(),
        failures.join("\n\n")
    );
    assert!(
        checked > 1000,
        "too few byte oracle comparisons ran: {checked}"
    );
    assert!(
        dual > 1000,
        "too few byte front-end comparisons ran: {dual}"
    );
    assert!(
        non_utf8 > 100,
        "byte mode was never given invalid UTF-8: {non_utf8}"
    );
}
