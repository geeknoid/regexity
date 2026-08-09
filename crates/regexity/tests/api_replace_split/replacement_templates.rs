//! Replacement-template expansion must agree with the `regex` crate, including
//! the bare `$name` form: the name is the longest run of `[0-9A-Za-z_]`, looked
//! up as a group number first and then as a group name, with unknown references
//! expanding to nothing and a nameless `$` staying literal.

use regexity::{Regex, regex};

regex!(Kv, r"(?<key>\w+)=(?<val>\d+)");

const TEMPLATES: &[&str] = &[
    "$key",
    "$val",
    "$key:$val",
    "$1",
    "$2",
    "$0",
    "$1a",
    "${1}a",
    "$key_x",
    "$",
    "$$",
    "$$key",
    "$nope",
    "$key-$val",
    "$1$2",
    "x$2y",
    "${key}",
    "${val}",
    "${0}",
    "$ key",
    "$12",
    "$key ",
    "plain text",
    "",
    "a$",
    "$_",
    "${nope}",
    "$KEY",
];

#[test]
fn expand_matches_the_regex_crate() {
    let oracle = regex::Regex::new(r"(?<key>\w+)=(?<val>\d+)")
        .expect("test fixture must compile or produce the expected match");
    let haystack = "a=1";
    let ours = Kv
        .captures(haystack)
        .expect("test fixture must compile or produce the expected match");
    let theirs = oracle
        .captures(haystack)
        .expect("test fixture must compile or produce the expected match");
    for t in TEMPLATES {
        let (mut got, mut want) = (String::new(), String::new());
        ours.expand(t, &mut got);
        theirs.expand(t, &mut want);
        assert_eq!(got, want, "expand({t:?})");
    }
}

#[test]
fn replace_all_matches_the_regex_crate() {
    let oracle = regex::Regex::new(r"(?<key>\w+)=(?<val>\d+)")
        .expect("test fixture must compile or produce the expected match");
    let haystack = "a=1, bb=22";
    for t in TEMPLATES {
        let got = Kv.replace_all(haystack, *t);
        let want = oracle.replace_all(haystack, *t);
        assert_eq!(got, want, "replace_all({t:?})");
    }
}

regex!(Opt, r"(a)?(b)");

/// Templates that tell a group which exists but did not participate apart from
/// one that does not exist at all. Both expand to nothing, but they reach that
/// answer down different paths and converge on the same `None` in `replacer.rs`,
/// so a template referencing only the out-of-range case cannot distinguish them.
const OPT_TEMPLATES: &[&str] = &["[$1]", "[$2]", "[$3]", "$1$2", "[${1}]", "<$1|$2>"];

#[test]
fn a_group_that_exists_but_did_not_participate_expands_to_nothing() {
    let oracle = regex::Regex::new(r"(a)?(b)")
        .expect("test fixture must compile or produce the expected match");
    // `"b"` leaves group 1 unset while group 2 is set; `"ab"` sets both. Running
    // the same templates over both means the two differ *only* in participation,
    // so treating an unset group as anything but empty breaks exactly one of them.
    for haystack in ["b", "ab"] {
        let ours = Opt
            .captures(haystack)
            .expect("test fixture must compile or produce the expected match");
        let theirs = oracle
            .captures(haystack)
            .expect("test fixture must compile or produce the expected match");
        for t in OPT_TEMPLATES {
            let (mut got, mut want) = (String::new(), String::new());
            ours.expand(t, &mut got);
            theirs.expand(t, &mut want);
            assert_eq!(got, want, "expand({t:?}) on {haystack:?}");

            let got = Opt.replace_all(haystack, *t);
            let want = oracle.replace_all(haystack, *t);
            assert_eq!(got, want, "replace_all({t:?}) on {haystack:?}");
        }
    }

    // Pinned outright as well as compared: parity alone would still hold if both
    // engines expanded an unset group to something other than nothing.
    let mut got = String::new();
    Opt.captures("b")
        .expect("test fixture must compile or produce the expected match")
        .expand("[$1]", &mut got);
    assert_eq!(got, "[]");
    assert_eq!(Opt.replace_all("b", "[$1]"), "[]");
    // The participating group is unaffected by any of this.
    assert_eq!(Opt.replace_all("ab", "[$1]"), "[a]");
}
