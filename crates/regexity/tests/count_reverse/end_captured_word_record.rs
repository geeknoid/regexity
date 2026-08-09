#![allow(missing_docs, reason = "test code")]

use core::iter;

use regexity::{Regex, regex};

const PATTERN: &str = r"(\w+)Controller(?:::(?:\w+)Action)?$";

regex!(
    ControllerAction,
    r"(\w+)Controller(?:::(?:\w+)Action)?$",
    dialect = Rust
);

#[test]
fn captured_end_record_matches_regex_across_suffixes_and_offsets() {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    for haystack in [
        "",
        "Controller",
        "aController",
        "alphaController",
        "alphaController\n",
        "alphaController::betaAction",
        "alphaController::betaAction\n",
        "alphaController::Action",
        "alphaController::βAction",
        "éController::βAction",
        "aController::bAction!",
        "aController::bAction\r\n",
        "prefix-aController::bAction",
        "aController::bAction otherController",
        "aController::bActionotherAction",
        "fooController::barAction and bazController",
    ] {
        assert_eq!(
            ControllerAction.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
        for from in haystack
            .char_indices()
            .map(|(index, _)| index)
            .chain(iter::once(haystack.len()))
        {
            assert_eq!(
                ControllerAction.is_match_at(haystack, from),
                reference.is_match_at(haystack, from),
                "{haystack:?} from={from}"
            );
            assert_eq!(
                ControllerAction.find_at(haystack, from).map(|m| m.range()),
                reference.find_at(haystack, from).map(|m| m.range()),
                "{haystack:?} from={from}"
            );
            assert_eq!(
                ControllerAction
                    .captures_at(haystack, from)
                    .map(|c| (c.overall().range(), c.get(1).map(|m| m.range()))),
                reference.captures_at(haystack, from).map(|c| (
                    c.get(0)
                        .expect("test fixture must compile or produce the expected match")
                        .range(),
                    c.get(1).map(|m| m.range())
                )),
                "{haystack:?} from={from}"
            );
        }
    }
}
