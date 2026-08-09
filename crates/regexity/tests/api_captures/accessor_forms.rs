//! Public captures contracts.

use regexity::{Regex, regex};

regex!(MacroPhone, r"\d{3}-\d{4}");

regex!(KvNamed, r"(?<key>\w+)=(?<val>\w+)");

regex!(KvPair, r"(\w+)=(\w+)");

regex!(Named2, r"(?<year>\d{4})-(?<month>\d{2})");

regex!(AsciiW, r"(?-u)\w+");

#[test]
fn match_and_capture_accessors_preserve_named_group_iteration() {
    let m = MacroPhone
        .find("call 555-1234 now")
        .expect("test fixture must compile or produce the expected match");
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

    let caps = KvPair
        .captures("x=42")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(&caps[0], "x=42");
    assert_eq!(&caps[1], "x");
    assert_eq!(&caps[2], "42");
    let named = KvNamed
        .captures("k=v")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(&named["key"], "k");
    assert_eq!(&named["val"], "v");
    let texts: Vec<Option<&str>> = caps.iter().map(|m| m.map(|m| m.as_str())).collect();
    assert_eq!(texts, vec![Some("x=42"), Some("x"), Some("42")]);
    let (full, [k, v]) = caps.extract();
    assert_eq!(full, "x=42");
    assert_eq!(k, "x");
    assert_eq!(v, "42");
    let mut buf = String::from("> ");
    caps.expand("${1}=${2}", &mut buf);
    assert_eq!(buf, "> x=42");
    // Named captures via Named2.
    let c = Named2
        .captures("2026-06")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(c.name_text("year"), Some("2026"));
    assert_eq!(c.name_text("month"), Some("06"));

    {
        let pairs: Vec<(String, String)> = KvNamed
            .captures_iter("a=1 b=2")
            .map(|c| {
                (
                    c.name_text("key")
                        .expect("test fixture must compile or produce the expected match")
                        .to_string(),
                    c.name_text("val")
                        .expect("test fixture must compile or produce the expected match")
                        .to_string(),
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
        let group_names = KvNamed.capture_names();
        assert_eq!(group_names.len(), 3);
        let mut cloned = group_names.clone();
        assert_eq!(cloned.next(), Some(None));
        assert_eq!(cloned.len(), 2);
        assert_eq!(group_names.count(), 3);
    }
}
