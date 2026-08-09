//! Public macros contracts.

use regexity::{Regex, regex};

regex!(MacroPhone, r"\d{3}-\d{4}");

regex!(MacroGreeting, r"hello|hi|hey", case_insensitive);

regex!(MacroLine, r"^\w+$", multi_line);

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
