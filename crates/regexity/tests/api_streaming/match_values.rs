//! Public streaming contracts.

use regexity::{Push, Pushable, regex};

regex!(Digits, r"[0-9]{1,9}", push);

/// Every `PushMatch` accessor. A pushed match cannot outlive the window, so
/// these are the only way to read one, and none of them was exercised.
#[test]
fn a_push_match_reports_its_span_every_way_it_offers() {
    let mut seen = Vec::new();
    let mut p = Digits::pusher();
    let mut collect = |m: regexity::PushMatch<'_, str>| {
        seen.push((
            m.range(),
            m.as_str().to_owned(),
            m.as_bytes().to_vec(),
            m.as_haystack().to_owned(),
            m.len(),
            m.is_empty(),
        ));
    };
    p.push("ab12cd345", &mut collect);
    p.finish(&mut collect);

    assert_eq!(seen.len(), 2, "two runs of digits: {seen:?}");

    let (range, text, bytes, haystack, len, empty) = seen[0].clone();
    assert_eq!(range, 2..4, "offsets are absolute over the whole stream");
    assert_eq!(text, "12");
    assert_eq!(bytes, b"12");
    assert_eq!(haystack, "12", "`as_haystack` is the same span as `as_str`");
    assert_eq!(len, 2);
    assert_eq!(len as u64, range.end - range.start);
    assert!(!empty);

    let (range, text, ..) = seen[1].clone();
    assert_eq!((range, text.as_str()), (6..9, "345"));
}
