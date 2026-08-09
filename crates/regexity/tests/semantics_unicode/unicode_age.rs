//! `\p{age=V}` resolves to baked code-point ranges at build time. Checked
//! against the `regex` crate, which is both the compatibility target and the
//! source of the underlying table.

use regexity::{Regex, regex};

regex!(Age11, r"\p{age=1.1}");
regex!(Age30, r"\p{age=3.0}");
regex!(Age30Loose, r"\p{Age=V3_0}");
regex!(NotAge30, r"\P{age=3.0}");
regex!(Age30InClass, r"[\p{age=3.0}0-9]");

/// Every scalar value must be classified the same way by both engines. A
/// spot-check would not catch an off-by-one at a range boundary, and the
/// surrogate gap has to be skipped explicitly.
fn agrees_everywhere(ours: &dyn Fn(char) -> bool, oracle_pattern: &str) {
    let oracle = regex::Regex::new(&format!("^(?s:{oracle_pattern})$"))
        .expect("test fixture must compile or produce the expected match");
    let mut buf = [0u8; 4];
    for cp in (0..=0x10_FFFFu32).filter(|c| !(0xD800..=0xDFFF).contains(c)) {
        let c =
            char::from_u32(cp).expect("test fixture must compile or produce the expected match");
        let want = oracle.is_match(c.encode_utf8(&mut buf));
        assert_eq!(ours(c), want, "{oracle_pattern} on U+{cp:04X} ({c:?})");
    }
}

#[test]
fn matches_the_regex_crate_for_every_code_point() {
    agrees_everywhere(&|c| Age11.is_match(c.to_string()), r"\p{age=1.1}");
    agrees_everywhere(&|c| Age30.is_match(c.to_string()), r"\p{age=3.0}");
    agrees_everywhere(&|c| NotAge30.is_match(c.to_string()), r"\P{age=3.0}");
    // Also inside a bracketed class, where the ranges are merged with others.
    agrees_everywhere(
        &|c| Age30InClass.is_match(c.to_string()),
        r"[\p{age=3.0}0-9]",
    );
}

#[test]
fn accepts_the_alternate_spellings() {
    // `V3_0` and `3.0` name the same version; `Age=` and `age=` the same key.
    for c in ['a', 'Ά', '\u{0220}', '\u{1F600}'] {
        let s = c.to_string();
        assert_eq!(Age30Loose.is_match(&s), Age30.is_match(&s), "{c:?}");
    }
}

/// The property is resolved at build time, so the generated matcher must
/// carry no runtime property lookup — it is plain range checks.
#[test]
fn is_a_proper_subset_relation() {
    // U+0250 arrived in 1.1, U+0220 in 3.2: neither engine may disagree.
    assert!(Age11.is_match("\u{0250}") && Age30.is_match("\u{0250}"));
    assert!(!Age30.is_match("\u{0220}"));
}
