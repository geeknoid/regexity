#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r#"(?is)(<img\b[^>]*\bsrc\s*=\s*)(?:"([^"]+)"|'([^']+)'|([^\s"'=<>`]+))"#;

regex!(
    ImageSource,
    r#"(?is)(<img\b[^>]*\bsrc\s*=\s*)(?:"([^"]+)"|'([^']+)'|([^\s"'=<>`]+))"#,
    dialect = Rust
);

fn assert_parity(haystack: &str) {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    let expected = reference
        .captures_iter(haystack)
        .map(|captures| {
            (0..5)
                .map(|index| {
                    captures.get(index).map(|matched| {
                        (matched.start(), matched.end(), matched.as_str().to_owned())
                    })
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let actual = ImageSource
        .captures_iter(haystack)
        .map(|captures| {
            (0..5)
                .map(|index| {
                    captures.get(index).map(|matched| {
                        (matched.start(), matched.end(), matched.as_str().to_owned())
                    })
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    assert_eq!(actual, expected, "{haystack:?}");
    assert_eq!(ImageSource.count(haystack), expected.len(), "{haystack:?}");
}

#[test]
fn quoted_unquoted_and_folded_attributes_match_reference() {
    for haystack in [
        r#"<img src="a.png">"#,
        r"<IMG SRC='A.PNG'>",
        "<img ſrc=folded.png>",
        "<img\u{2003}src\u{2009}=\u{3000}\"unicode.png\">",
        r"<img alt=x src=plain.png>",
        r#"<img src="a>b.png">"#,
        r#"<img src="first" data=x src='second'>"#,
        r#"<img src="ok" src="">"#,
        r"<img src='one'><IMG SRC=two>",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn boundaries_branch_priority_and_malformed_inputs_match_reference() {
    for haystack in [
        r#"<image src="no">"#,
        r#"<imgé src="no">"#,
        r#"<img-src="yes">"#,
        r#"<img xsrc="no">"#,
        r#"<img data-src="yes">"#,
        r#"<img src="">"#,
        r"<img src=''>",
        r#"<img src="unterminated>"#,
        r"<img src='unterminated>",
        r"<img src=`no`>",
        r"<img src==no>",
        r#"<img src=no value src="later">"#,
        r#"<img alt="<img src='nested'>"#,
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn dense_attribute_candidates_match_reference() {
    let dense_valid = format!(
        "<IMG {} SRC = \"final.png\">",
        "data-src=no xsrc=no src=\"earlier\" ".repeat(8_192)
    );
    assert_parity(&dense_valid);

    let dense_invalid = format!(
        "<img {}>",
        "xsrc=no src=\"\" src=' ' src=`bad` ".repeat(8_192)
    );
    assert_parity(&dense_invalid);

    let many_tags = "<img xsrc=no><IMG data-src='ok'>".repeat(4_096);
    assert_parity(&many_tags);
}

#[test]
fn randomized_html_like_streams_match_reference() {
    let fragments = [
        "<img",
        "<IMG",
        "<image",
        " src",
        " SRC",
        " ſrc",
        " xsrc",
        " data-src",
        " = ",
        "=",
        "\"value\"",
        "'value'",
        "plain",
        "\"\"",
        "'",
        ">",
        "\u{2003}",
        "\n",
        " text ",
    ];
    let mut state = 0x243f_6a88_u32;
    for _ in 0..512 {
        let mut haystack = String::new();
        for _ in 0..48 {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            haystack.push_str(fragments[(state as usize) % fragments.len()]);
        }
        assert_parity(&haystack);
    }
}
