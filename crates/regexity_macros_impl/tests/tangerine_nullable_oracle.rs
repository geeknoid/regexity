//! Pin the oracle's nullable capture priority before comparing generated NFAs.

#[test]
fn rust_regex_nullable_star_and_plus_capture_priority() {
    for pattern in [
        r"(a?)*", r"(a?)+", r"(a|b|)*", r"(a|b|)+", r"((a?)*)", r"((a?)+)",
    ] {
        let reference = regex::Regex::new(pattern).expect("nullable oracle pattern compiles");
        for text in ["", "a", "ab"] {
            let captures = reference.captures(text).expect("nullable pattern matches");
            let groups: Vec<_> = captures
                .iter()
                .map(|matched| matched.map(|matched| (matched.start(), matched.end())))
                .collect();
            println!("{pattern:?} / {text:?} => {groups:?}");
        }
    }
    for pattern in [r"(a?)*", r"(a|b|)*", r"(a?)+", r"(a|b|)+"] {
        let reference = regex::Regex::new(pattern).expect("star oracle pattern compiles");
        let captures = reference.captures("a").expect("star matches a");
        assert_eq!(captures.get(1).map(|m| (m.start(), m.end())), Some((0, 1)));
    }
    for pattern in [r"(a|b|)*", r"(a|b|)+"] {
        let reference = regex::Regex::new(pattern).expect("nullable oracle pattern compiles");
        let captures = reference.captures("ab").expect("nullable loop matches ab");
        assert_eq!(captures.get(1).map(|m| (m.start(), m.end())), Some((1, 2)));
    }
}
