//! Public search contracts.

use regexity::{Regex, regex};

regex!(MacroPhone, r"\d{3}-\d{4}");

fn count_with<R: Regex>(re: &R, input: &str) -> usize {
    re.count(input)
}

fn redact_with<R: Regex>(re: &R, input: &str) -> String {
    re.replace_all(input, "#").into_owned()
}

#[test]
fn generic_and_owned_inputs_preserve_offsets_and_pattern_text() {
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

    {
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
        assert_eq!(MacroPhone.as_str(), r"\d{3}-\d{4}");
    }
}
