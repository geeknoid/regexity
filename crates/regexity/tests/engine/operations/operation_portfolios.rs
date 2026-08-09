//! Focused differential coverage for replacement and split operation lowerings.

use regexity::{Push, Pushable, Regex, regex};

regex!(AnchoredPair, r"\A(ab)");
regex!(AnchoredEmpty, r"\A()");
regex!(GeneralAnchored, r"\A((?:ab|a)b)");
regex!(StreamingPair, r"(ab)", push);

#[test]
fn replacement_portfolio_matches_regex_for_literals_captures_and_empty_matches() {
    let oracle = regex::Regex::new(r"\A(ab)")
        .expect("test fixture must compile or produce the expected match");
    for haystack in ["", "ab", "abxxab", "xxxxxxxxxxxxxxxx"] {
        assert_eq!(
            AnchoredPair.replace(haystack, "xy"),
            oracle.replace(haystack, "xy")
        );
        assert_eq!(
            AnchoredPair.replace_all(haystack, "$1$1"),
            oracle.replace_all(haystack, "$1$1")
        );
        assert_eq!(
            AnchoredPair.replacen(haystack, 0, "$1"),
            oracle.replacen(haystack, 0, "$1")
        );
        assert_eq!(
            AnchoredPair.replacen(haystack, 1, "$1"),
            oracle.replacen(haystack, 1, "$1")
        );
    }

    let empty_oracle = regex::Regex::new(r"\A()")
        .expect("test fixture must compile or produce the expected match");
    for haystack in ["", "a", "abcdefgh"] {
        assert_eq!(
            AnchoredEmpty.replace_all(haystack, "-"),
            empty_oracle.replace_all(haystack, "-")
        );
    }
}

#[test]
fn split_portfolio_matches_regex_for_limits_and_empty_matches() {
    let oracle = regex::Regex::new(r"\A(ab)")
        .expect("test fixture must compile or produce the expected match");
    for haystack in ["", "ab", "abxxab", "xxxxxxxxxxxxxxxx"] {
        assert_eq!(
            AnchoredPair.split(haystack).collect::<Vec<_>>(),
            oracle.split(haystack).collect::<Vec<_>>()
        );
        for limit in [0, 1, 2, 8, usize::MAX] {
            assert_eq!(
                AnchoredPair.splitn(haystack, limit).collect::<Vec<_>>(),
                oracle.splitn(haystack, limit).collect::<Vec<_>>()
            );
        }
    }
    let empty_oracle = regex::Regex::new(r"\A()")
        .expect("test fixture must compile or produce the expected match");
    for haystack in ["", "a", "abcdefgh"] {
        assert_eq!(
            AnchoredEmpty.split(haystack).collect::<Vec<_>>(),
            empty_oracle.split(haystack).collect::<Vec<_>>()
        );
    }
}

#[test]
fn single_eligible_anchored_route_matches_regex_at_supplied_starts() {
    let oracle = regex::Regex::new(r"\A((?:ab|a)b)")
        .expect("test fixture must compile or produce the expected match");
    for haystack in ["", "ab", "abb", "abxx", "xxab"] {
        for start in 0..=haystack.len() {
            assert_eq!(
                GeneralAnchored.is_match_at(haystack, start),
                oracle.is_match_at(haystack, start)
            );
            assert_eq!(
                GeneralAnchored.find_at(haystack, start).map(|m| m.range()),
                oracle.find_at(haystack, start).map(|m| m.range())
            );
            assert_eq!(
                GeneralAnchored
                    .captures_at(haystack, start)
                    .map(|c| c.overall().range()),
                oracle.captures_at(haystack, start).map(|c| c
                    .get(0)
                    .expect("test fixture must compile or produce the expected match")
                    .range())
            );
        }
    }
}

#[test]
fn delegated_push_route_matches_whole_haystack_enumeration() {
    let haystack = "xxabxxxxab";
    let expected = StreamingPair
        .find_iter(haystack)
        .map(|m| (m.start() as u64, m.end() as u64))
        .collect::<Vec<_>>();
    for split in 0..=haystack.len() {
        let mut pusher = StreamingPair::pusher();
        let mut actual = Vec::new();
        pusher.push(&haystack[..split], |m| actual.push((m.start(), m.end())));
        pusher.push(&haystack[split..], |m| actual.push((m.start(), m.end())));
        pusher.finish(|m| actual.push((m.start(), m.end())));
        assert_eq!(actual, expected, "chunk boundary {split}");
    }
}
