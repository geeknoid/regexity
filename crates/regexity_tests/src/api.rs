//! API-surface / ergonomics tests: the `Regex`/`RegexSet` trait methods and
//! capture APIs, not pattern correctness, which the data-driven suites cover.
//!
//! The matchers here are defined with the `regex!`/`regex_set!` macros, and no
//! other module in the crate names them.

use regexity::{regex, regex_set};

regex!(MacroPhone, r"\d{3}-\d{4}");
regex!(MacroGreeting, r"hello|hi|hey", case_insensitive);
regex!(KvNamed, r"(?<key>\w+)=(?<val>\w+)");
regex!(MacroLine, r"^\w+$", multi_line);
regex!(Ws, r"\s+");
regex!(KvPair, r"(\w+)=(\w+)");
regex!(Named2, r"(?<year>\d{4})-(?<month>\d{2})");
regex!(AsciiW, r"(?-u)\w+");

regex_set!(SetKinds, [r"^\d+$", r"^[a-z]+$", r"foo", r"bar"]);
regex_set!(SetEmpty, []);
regex_set!(SetCi, [r"hello", r"WORLD"], case_insensitive);
regex_set!(SetMixed, [r"foo\d+", r".*x"]);
regex_set!(SetStraddle, [r"deadbeef", r"foobar", r"abc", r"bcd"]);

use crate::*;
use regexity::RegexSet;

#[test]
fn macro_definitions_and_flags() {
    assert!(MacroPhone.is_match("call 555-1234 now"));
    assert_eq!(
        MacroPhone.find("555-1234").map(|m| (m.start(), m.end())),
        Some((0, 8))
    );
    assert!(!MacroPhone.is_match("55-1234"));
    assert!(MacroGreeting.is_match("HELLO there"));
    assert!(MacroGreeting.is_match("Hey!"));
    assert!(!MacroGreeting.is_match("goodbye"));
    // The `multi_line` flag identifier makes `^`/`$` match per line.
    let spans: Vec<(usize, usize)> = MacroLine
        .find_iter("ab\ncd")
        .map(|m| (m.start(), m.end()))
        .collect();
    assert_eq!(spans, vec![(0, 2), (3, 5)]);
}

#[test]
fn regex_crate_parity_methods() {
    assert_eq!(
        MacroPhone
            .find_at("a 555-1234 555-9999", 11)
            .map(|m| (m.start(), m.end())),
        Some((11, 19))
    );
    assert!(MacroPhone.is_match_at("xx 555-1234", 3));
    assert!(!MacroPhone.is_match_at("555-1234 yy", 3));
    let spans: Vec<(usize, usize)> = MacroPhone
        .find_iter("555-1234 999-8888")
        .map(|m| (m.start(), m.end()))
        .collect();
    assert_eq!(spans, vec![(0, 8), (9, 17)]);
    let pairs: Vec<(String, String)> = KvNamed
        .captures_iter("a=1 b=2")
        .map(|c| {
            (
                c.name_text("key").unwrap().to_string(),
                c.name_text("val").unwrap().to_string(),
            )
        })
        .collect();
    assert_eq!(
        pairs,
        vec![("a".into(), "1".into()), ("b".into(), "2".into())]
    );
    assert_eq!(KvNamed.captures_len(), 3);
    assert_eq!(
        KvNamed.capture_names().collect::<Vec<_>>(),
        vec![None, Some("key"), Some("val")]
    );
    let names = KvNamed.capture_names();
    assert_eq!(names.len(), 3);
    let mut cloned = names.clone();
    assert_eq!(cloned.next(), Some(None));
    assert_eq!(cloned.len(), 2);
    assert_eq!(names.count(), 3);
    assert_eq!(
        MacroPhone.replacen("555-1234 999-8888 111-2222", 2, "X"),
        "X X 111-2222"
    );
    assert_eq!(
        Ws.splitn("a b c d", 2).collect::<Vec<_>>(),
        vec!["a", "b c d"]
    );
    assert_eq!(MacroPhone.as_str(), r"\d{3}-\d{4}");
}

fn count_with<R: Regex>(re: &R, input: &str) -> usize {
    re.count(input)
}
fn redact_with<R: Regex>(re: &R, input: &str) -> String {
    re.replace_all(input, "#").into_owned()
}

#[test]
fn regex_trait_is_generic_and_asref() {
    assert_eq!(count_with(&MacroPhone, "555-1234 and 555-9999"), 2);
    assert_eq!(redact_with(&MacroPhone, "call 555-1234"), "call #");
    assert_eq!(
        MacroPhone.split("555-1234 555-9999").collect::<Vec<_>>(),
        vec!["", " ", ""]
    );
    let owned: String = "call 555-1234".to_string();
    assert!(MacroPhone.is_match(&owned));
    assert!(MacroPhone.is_match(owned.clone()));
    assert!(MacroPhone.is_match("555-1234"));
    assert_eq!(
        MacroPhone.replace_all(&String::from("555-1234 555-9999"), String::from("X")),
        "X X"
    );
    assert_eq!(
        MacroPhone.split(&owned).collect::<Vec<_>>(),
        vec!["call ", ""]
    );
}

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

#[test]
fn replace_split_and_closures() {
    assert_eq!(Ws.replace_all("a  b\tc", "-"), "a-b-c");
    assert_eq!(Ws.replace("a b c", "-"), "a-b c");
    assert_eq!(KvPair.replace_all("x=1, y=2", "${2}:${1}"), "1:x, 2:y");
    assert_eq!(KvPair.replace_all("x=1", "$1 -> $2"), "x -> 1");
    assert_eq!(Ws.replace_all("a b", "$$"), "a$b");
    assert_eq!(Ws.split("a  b c").collect::<Vec<_>>(), vec!["a", "b", "c"]);
    assert_eq!(Ws.split("nospace").collect::<Vec<_>>(), vec!["nospace"]);
    assert_eq!(
        KvPair
            .replace_all("x=1, y=2", |c: &regexity::Captures| c
                .text(2)
                .unwrap_or("")
                .to_string())
            .into_owned(),
        "1, 2"
    );
    assert_eq!(
        Ws.find_iter("a  b c").next().map(|m| (m.start(), m.end())),
        Some((1, 3))
    );
    assert_eq!(KvPair.captures_iter("x=1, y=2").take(1).count(), 1);
}

#[test]
fn match_and_capture_accessors() {
    let m = MacroPhone.find("call 555-1234 now").unwrap();
    assert_eq!(m.as_str(), "555-1234");
    assert_eq!(m.range(), 5..13);
    assert_eq!((m.start(), m.end()), (5, 13));
    assert_eq!(m.len(), 8);
    assert!(!m.is_empty());
    let words: Vec<&str> = AsciiW
        .find_iter("foo bar baz")
        .map(|m| m.as_str())
        .collect();
    assert_eq!(words, vec!["foo", "bar", "baz"]);

    let caps = KvPair.captures("x=42").unwrap();
    assert_eq!(&caps[0], "x=42");
    assert_eq!(&caps[1], "x");
    assert_eq!(&caps[2], "42");
    let named = KvNamed.captures("k=v").unwrap();
    assert_eq!(&named["key"], "k");
    assert_eq!(&named["val"], "v");
    let texts: Vec<Option<&str>> = caps.iter().map(|m| m.map(|m| m.as_str())).collect();
    assert_eq!(texts, vec![Some("x=42"), Some("x"), Some("42")]);
    let (full, [k, v]) = caps.extract();
    assert_eq!(full, "x=42");
    assert_eq!((k, v), ("x", "42"));
    let mut buf = String::from("> ");
    caps.expand("${1}=${2}", &mut buf);
    assert_eq!(buf, "> x=42");
    // Named captures via Named2.
    let c = Named2.captures("2026-06").unwrap();
    assert_eq!(c.name_text("year"), Some("2026"));
    assert_eq!(c.name_text("month"), Some("06"));
}

#[test]
fn capture_locations_reuse() {
    let mut locs = KvPair.capture_locations();
    let m = KvPair.captures_read(&mut locs, "ab=12").unwrap();
    assert_eq!(m.as_str(), "ab=12");
    assert_eq!(locs.len(), 3);
    assert_eq!(locs.get(0), Some((0, 5)));
    assert_eq!(locs.get(1), Some((0, 2)));
    assert_eq!(locs.get(2), Some((3, 5)));
    let m2 = KvPair.captures_read_at(&mut locs, "zz cd=9", 0).unwrap();
    assert_eq!(m2.as_str(), "cd=9");
    assert_eq!(locs.get(2), Some((6, 7)));
    assert!(KvPair.captures_read(&mut locs, "no pairs here").is_none());
}
