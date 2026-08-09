#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r"^[\d \w\+\-=\.:/@]*$";

regex!(RustUnion, r"^[\d \w\+\-=\.:/@]*$", dialect = Rust);
regex!(PythonUnion, r"^[\d \w\+\-=\.:/@]*$", dialect = Python);
regex!(Signs, r"^[-+]+$", dialect = Rust);

fn assert_rust_parity(haystack: &str) {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        RustUnion.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        RustUnion.find(haystack).map(|matched| matched.range()),
        reference.find(haystack).map(|matched| matched.range()),
        "{haystack:?}"
    );
}

#[test]
fn empty_ascii_unicode_and_end_semantics_are_exact() {
    for haystack in [
        "",
        "abc XYZ_123",
        "+-=.:/@",
        "１２３ 世界",
        "١٢٣_é",
        "a\u{0301}",
        "!",
        "valid?",
        "abc\n",
        "\n",
        "abc\r\n",
    ] {
        assert_rust_parity(haystack);
        assert_eq!(
            PythonUnion.count(haystack),
            usize::from(PythonUnion.find(haystack).is_some()),
            "{haystack:?}"
        );
    }
    assert_eq!(PythonUnion.count("abc\n"), 1);
    assert_eq!(PythonUnion.count("abc!\n"), 0);
}

#[test]
fn randomized_unicode_unions_match_generic_find() {
    let tokens = [
        "a", "Z", "0", "１２", "١", "世界", "é", "\u{0301}", "_", " ", "+", "-", "=", ".", ":",
        "/", "@", "!", "\n",
    ];
    let mut state = 0x9e37_79b9u32;
    for _ in 0..1024 {
        let mut haystack = String::new();
        for _ in 0..24 {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            haystack.push_str(tokens[(state as usize) % tokens.len()]);
        }
        assert_rust_parity(&haystack);
        assert_eq!(
            PythonUnion.count(&haystack),
            usize::from(PythonUnion.find(&haystack).is_some()),
            "{haystack:?}"
        );
    }
}

#[test]
fn long_ascii_inputs_use_whole_haystack_semantics() {
    for haystack in [
        "aZ09_ +-=.:/@".repeat(32 * 1024),
        format!("{}!", "aZ09_ +-=.:/@".repeat(32 * 1024)),
        "１２世界_+".repeat(16 * 1024),
    ] {
        assert_rust_parity(&haystack);
    }
}

#[test]
fn finite_two_byte_class_plus_preserves_bounds_and_end_semantics() {
    let reference = regex::Regex::new(r"^[-+]+$")
        .expect("test fixture must compile or produce the expected match");
    for haystack in [
        "",
        "+",
        "-",
        "+-",
        &"-+".repeat(16),
        "++x",
        "x++",
        "+\n",
        "++\r\n",
        &"+".repeat(64 * 1024),
    ] {
        assert_eq!(
            Signs.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
        assert_eq!(
            Signs.find(haystack).map(|matched| matched.range()),
            reference.find(haystack).map(|matched| matched.range()),
            "{haystack:?}"
        );
    }
}
