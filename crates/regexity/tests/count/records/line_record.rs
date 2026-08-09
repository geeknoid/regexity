#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    LazyLineChain,
    r"\s*(.*?)~(.*?) : (.*?)!(.+)",
    dialect = Rust
);
regex!(
    LazyGlobalChain,
    r"(?s:.*?)~(?s:.*?) : (?s:.*?)!(?s:.+)",
    dialect = Rust
);
regex!(
    LineEatingPrefixChain,
    r"[\s~:!a-z]*.*?~.*?:.*?!.+",
    dialect = Rust
);
regex!(LazyTerminalChain, r"\s*.*?~.*? : .*?!.+?", dialect = Rust);

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
#[test]
fn lazy_chains_require_a_final_character_and_preserve_line_and_prefix_priority() {
    fn check(matcher: impl Regex, pattern: &str) {
        let reference = regex::Regex::new(pattern)
            .expect("test fixture must compile or produce the expected match");
        for haystack in [
            "",
            "~ : !",
            "~ : !x",
            "~ : !\n",
            "~ : !\u{1f642}",
            "\u{2003}\n\t~ : !x",
            "~ : !x~ : !y",
            "~a:b!c\n~a:b!d",
            "~ : !\n~ : !x\n",
            "~ : !x\n~ : !y\n~ : !",
            "~ :\n !x",
            "first ~ next : final !x\r\nsecond ~ next : final !y",
            r"\s*(.*?)~(.*?) : (.*?)!(.+)",
        ] {
            assert_eq!(
                matcher.count(haystack),
                reference.find_iter(haystack).count(),
                "{pattern}: {haystack:?}"
            );
        }
    }
    check(LazyLineChain, r"\s*(.*?)~(.*?) : (.*?)!(.+)");
    check(LazyGlobalChain, r"(?s:.*?)~(?s:.*?) : (?s:.*?)!(?s:.+)");
    check(LineEatingPrefixChain, r"[\s~:!a-z]*.*?~.*?:.*?!.+");
    check(LazyTerminalChain, r"\s*.*?~.*? : .*?!.+?");
}

const PATTERN: &str = r"(?m)(?:^|\n)[^\n:]*?([A-Za-z_][A-Za-z0-9_]*):\s+(\S+)\s+(model|KV|compute|output|RS)\s+buffer size\s*=\s*([\d.]+)\s*MiB";

regex!(
    LineRecord,
    r"(?m)(?:^|\n)[^\n:]*?([A-Za-z_][A-Za-z0-9_]*):\s+(\S+)\s+(model|KV|compute|output|RS)\s+buffer size\s*=\s*([\d.]+)\s*MiB",
    dialect = Go
);

fn assert_parity(haystack: &str) {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        LineRecord.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        LineRecord
            .find_iter(haystack)
            .map(|matched| matched.as_str())
            .collect::<Vec<_>>(),
        reference
            .find_iter(haystack)
            .map(|matched| matched.as_str())
            .collect::<Vec<_>>(),
        "{haystack:?}"
    );
}

#[test]
fn line_records_cover_keywords_fields_and_unicode() {
    for keyword in ["model", "KV", "compute", "output", "RS"] {
        assert_parity(&format!(
            "prefix field_name: token {keyword} buffer size = 12.5 MiB"
        ));
    }
    for haystack in [
        "",
        "name: token model buffer size = 1 MiB",
        "\nname: token KV buffer size=2. MiB",
        "arbitrary prefix Name_1:\u{2003}令牌\u{2009}compute\u{2003}buffer size\u{2009}=\u{2003}١٢.٥\u{2009}MiB",
        "9abc: token model buffer size = 1 MiB",
        "prefix abc: token model buffer size = 1 MiB trailing",
        "name: token invalid buffer size = 1 MiB",
        "name: token model buffersize = 1 MiB",
        "name: token model buffer size = MiB",
        "name: token model buffer size = 1 MB",
        "name:: token model buffer size = 1 MiB",
        "name: token\nmodel buffer size = 1 MiB",
        "name: token model\nbuffer size = 1 MiB",
        "first: token model buffer size = 1 MiB\nsecond: value RS buffer size = 2 MiB",
        "bad line\nprefix third_name: value output buffer size = 3.0 MiB\nbad",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn dense_markers_and_long_lines_remain_linear() {
    let prose = "ordinary prose says buffer size often but has no structured record. ".repeat(8192);
    assert_parity(&prose);

    let long_line = format!(
        "{}field_name: token model buffer size = 123.5 MiB",
        "a".repeat(256 * 1024)
    );
    assert_parity(&long_line);

    let dense_then_valid = format!(
        "{}\nfield_name: token output buffer size = 7 MiB",
        "buffer size ".repeat(16 * 1024)
    );
    assert_parity(&dense_then_valid);
}

#[test]
fn randomized_line_records_match_reference() {
    let prefixes = ["", "prefix ", "123 ", "世界 "];
    let names = ["name", "_field", "A9", "9bad"];
    let tokens = ["token", "令牌", "x:y"];
    let keywords = ["model", "KV", "compute", "output", "RS", "bad"];
    let values = ["1", "12.5", "١٢.٥", ".", "bad"];
    let spaces = [" ", "  ", "\t", "\u{2003}"];
    let mut state = 0x243f_6a88u32;

    for _ in 0..512 {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let pick = |len: usize, shift: u32| ((state >> shift) as usize) % len;
        let line = format!(
            "{}{}:{}{}{}{}{}{}buffer size{}={}{}{}MiB",
            prefixes[pick(prefixes.len(), 0)],
            names[pick(names.len(), 3)],
            spaces[pick(spaces.len(), 6)],
            tokens[pick(tokens.len(), 9)],
            spaces[pick(spaces.len(), 12)],
            keywords[pick(keywords.len(), 15)],
            spaces[pick(spaces.len(), 18)],
            spaces[pick(spaces.len(), 21)],
            spaces[pick(spaces.len(), 24)],
            spaces[pick(spaces.len(), 27)],
            values[pick(values.len(), 5)],
            spaces[pick(spaces.len(), 11)],
        );
        assert_parity(&line);
        assert_parity(&format!("noise\n{line}\nmore noise"));
    }
}

#[test]
fn captures_remain_generic() {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    let haystack = "prefix field_name: token model buffer size = 12.5 MiB";
    let ours = LineRecord
        .captures(haystack)
        .expect("test fixture must compile or produce the expected match");
    let theirs = reference
        .captures(haystack)
        .expect("test fixture must compile or produce the expected match");
    for group in 0..LineRecord.captures_len() {
        assert_eq!(
            ours.get(group).map(|matched| matched.as_str()),
            theirs.get(group).map(|matched| matched.as_str()),
            "group {group}"
        );
    }
}
