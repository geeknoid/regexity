//! Independent dense-range and mixed Unicode literal-priority holdouts.

use regexity::_private::helpers::CiFoldedLiteralSet;

#[test]
fn original_non_ascii_literals_keep_priority_across_dense_ascii_ranges() {
    for lead in ["s", "\u{017f}", "k", "\u{212a}"] {
        let mut patterns: Vec<String> = (0..40).map(|i| format!("{lead}{i:03}")).collect();
        patterns.insert(0, format!("{lead}000x"));
        for prefer_teddy in [false, true] {
            let literals: Vec<&str> = patterns.iter().map(String::as_str).collect();
            let set = CiFoldedLiteralSet::new(&literals, prefer_teddy);
            let pattern = format!("(?i:{})", literals.join("|"));
            let reference = regex::Regex::new(&pattern).expect("literal oracle");
            for padding in [0, 15, 16, 31, 32, 63, 64] {
                for variant in ["s", "\u{017f}", "k", "\u{212a}"] {
                    let text = format!(
                        "{}{variant}000x {variant}039 {variant}040",
                        "!".repeat(padding)
                    );
                    let expected = reference.find(&text).map(|m| (m.start(), m.end()));
                    assert_eq!(
                        set.find(text.as_bytes(), 0),
                        expected,
                        "{pattern}: {text:?}"
                    );
                    assert_eq!(
                        set.count(text.as_bytes()),
                        reference.find_iter(&text).count()
                    );
                }
            }
        }
    }
}

#[test]
fn mixed_original_unicode_shorter_first_branch_remains_first() {
    let patterns = ["\u{017f}000", "s000x", "\u{212a}000x", "k000"];
    let reference = regex::Regex::new(&format!("(?i:{})", patterns.join("|"))).expect("oracle");
    for mode in 0..3 {
        let set = match mode {
            0 => CiFoldedLiteralSet::new(&patterns, false),
            1 => CiFoldedLiteralSet::new(&patterns, true),
            _ => CiFoldedLiteralSet::new_stable_teddy(&patterns),
        };
        for text in ["S000x K000x", "\u{017f}000x \u{212a}000x", "", "s000 k000"] {
            assert_eq!(
                set.find(text.as_bytes(), 0),
                reference.find(text).map(|m| (m.start(), m.end()))
            );
            assert_eq!(
                set.count(text.as_bytes()),
                reference.find_iter(text).count()
            );
        }
    }
}
