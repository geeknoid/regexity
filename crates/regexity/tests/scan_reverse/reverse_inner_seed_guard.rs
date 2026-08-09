#![allow(missing_docs, missing_debug_implementations, reason = "test helpers")]

use regexity::{Regex, regex};

const CREDENTIAL_PATTERN: &str = r"(?:^|[^A-Za-z0-9])(?:(AKIA[A-Z0-9]{16})|(ASIA[A-Z0-9]{16})|(ghp_[A-Za-z0-9]{36})|(github_pat_[A-Za-z0-9_]{40,60})|(xoxb-[0-9]{10,13}-[0-9]{10,13}-[A-Za-z0-9]{24})|(AIza[0-9A-Za-z_-]{35})|(sk_live_[0-9A-Za-z]{24})|(SG\.[A-Za-z0-9_-]{22}\.[A-Za-z0-9_-]{43}))";
const COLLISION_PATTERN: &str = r"(?:^|[^A-Za-z0-9])(?:(AKIA[A-Z]{2})|(KIA[0-9]{2})|(ghp_[a-z]{3})|(xoxb-[0-9]{3})|(AIza[a-z]{3})|(SG\.[a-z]{3}))";

regex!(
    Credential,
    r"(?:^|[^A-Za-z0-9])(?:(AKIA[A-Z0-9]{16})|(ASIA[A-Z0-9]{16})|(ghp_[A-Za-z0-9]{36})|(github_pat_[A-Za-z0-9_]{40,60})|(xoxb-[0-9]{10,13}-[0-9]{10,13}-[A-Za-z0-9]{24})|(AIza[0-9A-Za-z_-]{35})|(sk_live_[0-9A-Za-z]{24})|(SG\.[A-Za-z0-9_-]{22}\.[A-Za-z0-9_-]{43}))"
);
regex!(
    Collisions,
    r"(?:^|[^A-Za-z0-9])(?:(AKIA[A-Z]{2})|(KIA[0-9]{2})|(ghp_[a-z]{3})|(xoxb-[0-9]{3})|(AIza[a-z]{3})|(SG\.[a-z]{3}))"
);

fn check<R: Regex>(matcher: &R, reference: &regex::Regex, text: &str) {
    let expected: Vec<_> = reference
        .find_iter(text)
        .map(|m| (m.start(), m.end()))
        .collect();
    let actual: Vec<_> = matcher
        .find_iter(text)
        .map(|m| (m.start(), m.end()))
        .collect();
    assert_eq!(actual, expected, "{text:?}");
    assert_eq!(matcher.count(text), expected.len(), "{text:?}");
    assert_eq!(matcher.is_match(text), !expected.is_empty(), "{text:?}");
    let expected_captures: Vec<Vec<_>> = reference
        .captures_iter(text)
        .map(|captures| {
            (0..captures.len())
                .map(|group| captures.get(group).map(|m| (m.start(), m.end())))
                .collect()
        })
        .collect();
    let actual_captures: Vec<Vec<_>> = matcher
        .captures_iter(text)
        .map(|captures| {
            (0..reference.captures_len())
                .map(|group| captures.get(group).map(|m| (m.start(), m.end())))
                .collect()
        })
        .collect();
    assert_eq!(actual_captures, expected_captures, "{text:?}");
}

pub(crate) fn reverse_inner_seed_screens() -> usize {
    let credential = regex::Regex::new(CREDENTIAL_PATTERN)
        .expect("test fixture must compile or produce the expected match");
    let collisions = regex::Regex::new(COLLISION_PATTERN)
        .expect("test fixture must compile or produce the expected match");
    let mut cases = 0;
    for length in [0, 1, 7, 31, 32, 33, 127, 128, 129, 255, 256, 257, 4096] {
        for seed in [
            "K_S_x._z",
            " AKIA0123456789ABCDE! ghp_0123456789abcdefghijklmnopqrstuvw! ",
            " AKIA0123456789ABCDEF ASIA0123456789ABCDEF ",
            " ghp_0123456789abcdefghijklmnopqrstuvwxyzABCD ",
            " github_pat_abcdefghijklmnopqrstuvwxyz0123456789_ABCD ",
            " xoxb-1234567890-1234567890-abcdefghijklmnopqrstuvwx ",
            " AIzaabcdefghijklmnopqrstuvwxyz012345678 ",
            " sk_live_abcdefghijklmnopqrstuvwx ",
            " SG.abcdefghijklmnopqrstuv.abcdefghijklmnopqrstuvwxyz0123456789_ABCDEF ",
            "aAKIA0123456789ABCDEFz",
            "😃éЖ AKIABB KIA12 ghp_abc xoxb-123 AIzaabc SG.abc ",
            " AKIA12 KIA12 AKIABB KIAAA ",
        ] {
            let mut text = seed.repeat(length / seed.len() + 1);
            let mut end = length;
            while !text.is_char_boundary(end) {
                end -= 1;
            }
            text.truncate(end);
            for prefix in ["", " ", "a", "\n", "é", "😃"] {
                let input = format!("{prefix}{text}");
                check(&Credential, &credential, &input);
                check(&Collisions, &collisions, &input);
                cases += 2;
            }
        }
    }
    let alphabet = ['A', 'K', 'I', 'S', '_', '.', 'x', 'z'];
    for number in 0..8usize.pow(5) {
        let mut value = number;
        let mut text = String::new();
        for _ in 0..5 {
            text.push(alphabet[value % alphabet.len()]);
            value /= alphabet.len();
        }
        for ending in ["", " AKIABB", " KIA12", " ghp_abc"] {
            let input = format!("{text}{ending}");
            check(&Collisions, &collisions, &input);
            cases += 1;
        }
    }
    cases
}

#[test]
fn reverse_inner_seed_guards_preserve_spans_and_captures() {
    assert_eq!(reverse_inner_seed_screens(), 132_944);
}
