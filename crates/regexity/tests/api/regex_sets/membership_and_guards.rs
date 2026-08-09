//! Public regex sets contracts.

use regexity::{RegexSet, regex_set};

regex_set!(SetKinds, [r"^\d+$", r"^[a-z]+$", r"foo", r"bar"]);

regex_set!(SetEmpty, []);

regex_set!(SetCi, [r"hello", r"WORLD"], case_insensitive);

regex_set!(SetMixed, [r"foo\d+", r".*x"]);

regex_set!(SetStraddle, [r"deadbeef", r"foobar", r"abc", r"bcd"]);

#[test]
fn regex_set_matches_and_gating() {
    let m = SetKinds.matches("foozzz");
    assert_eq!(m.len(), 4);
    assert_eq!(m.iter().collect::<Vec<_>>(), vec![1, 2]);
    assert!(m.matched_any());
    assert!(m.matched(2));
    assert!(!m.matched(0));
    assert_eq!(SetKinds.matches("123").iter().collect::<Vec<_>>(), vec![0]);
    assert_eq!(
        SetKinds.matches("bar baz").iter().collect::<Vec<_>>(),
        vec![3]
    );
    assert!(SetKinds.is_match("123"));
    assert!(!SetKinds.is_match("FOO!@#"));
    assert_eq!(SetKinds.len(), 4);
    // Prefilter gating.
    let none = SetKinds.matches("XYZ987zzz");
    assert!(!none.matched(2));
    assert!(!none.matched(3));
    let mixed = SetMixed.matches("zzz foo12 x");
    assert!(mixed.matched(0));
    assert!(mixed.matched(1));
    let only_x = SetMixed.matches("aaax");
    assert!(!only_x.matched(0));
    assert!(only_x.matched(1));
}

#[test]
fn regex_set_empty_ci_and_straddling() {
    assert!(!SetEmpty.is_match("anything"));
    assert!(SetEmpty.is_empty());
    assert_eq!(SetEmpty.len(), 0);
    assert!(!SetEmpty.matches("x").matched_any());
    let cm = SetCi.matches("HELLO world");
    assert_eq!(cm.iter().collect::<Vec<_>>(), vec![0, 1]);
    assert!(!SetCi.is_match("nothing here"));
    // Straddling literals must still be reported.
    let m = SetStraddle.matches("xx deadbeefoobar yy");
    assert!(m.matched(0));
    assert!(m.matched(1));
    let m2 = SetStraddle.matches("zz abcd zz");
    assert!(m2.matched(2));
    assert!(m2.matched(3));
    let m3 = SetStraddle.matches("foobar ... deadbeef");
    assert_eq!(m3.iter().collect::<Vec<_>>(), vec![0, 1]);
    assert!(!SetStraddle.matches("nothing relevant").matched_any());
}
