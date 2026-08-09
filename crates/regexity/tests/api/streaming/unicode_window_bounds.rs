//! Symmetric-difference width must bound supplementary scalar push windows.

use regexity::{Push, Pushable, Regex, regex};

regex!(AsciiLeft, r"[a~~\x{10000}]{4}", dialect = Rust, push);
regex!(UnicodeLeft, r"[\x{10000}~~a]{4}", dialect = Rust, push);

fn check<R: Regex + Pushable>(matcher: &R) {
    assert_eq!(<R::Pusher as Push<str>>::MAX_MATCH_LEN, 16);
    assert_eq!(<R::Pusher as Push<str>>::RETENTION, 24);
    let reference = regex::Regex::new(matcher.as_str()).expect("Rust XOR syntax");
    for text in [
        "",
        "aaaa",
        "\u{10000}\u{10000}\u{10000}\u{10000}",
        "a\u{10000}a\u{10000}",
        "!\u{10000}\u{10000}\u{10000}\u{10000}!",
        "aaaaaaaaa\u{10000}\u{10000}\u{10000}\u{10000}",
    ] {
        let expected = reference
            .find_iter(text)
            .map(|m| {
                (
                    u64::try_from(m.start()).expect("small offset"),
                    u64::try_from(m.end()).expect("small offset"),
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(matcher.count(text), expected.len());
        let boundaries = text
            .char_indices()
            .map(|(at, _)| at)
            .chain([text.len()])
            .collect::<Vec<_>>();
        for &first in &boundaries {
            for &second in boundaries.iter().filter(|&&at| at >= first) {
                let mut pusher = R::Pusher::default();
                let mut actual = Vec::new();
                let mut from = 0;
                for end in [first, second, text.len()] {
                    pusher.push(&text[from..end], |m| actual.push((m.start(), m.end())));
                    from = end;
                }
                pusher.finish(|m| actual.push((m.start(), m.end())));
                assert_eq!(actual, expected, "{text:?}, cuts={first},{second}");
            }
        }
    }
}

#[test]
fn xor_supplementary_operands_preserve_push_bounds_and_chunked_matches() {
    check(&AsciiLeft);
    check(&UnicodeLeft);
}
