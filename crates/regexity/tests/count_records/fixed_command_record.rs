#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r#"syncthing\s+(v[^\s]+)\s+"([^"]+)"\s\(([^\s]+)\s+([^-]+)-([^)]+)\)\s+([^\s]+)[^\[]*(?:\[(.+)\])?$"#;

regex!(
    FixedCommandRecord,
    r#"syncthing\s+(v[^\s]+)\s+"([^"]+)"\s\(([^\s]+)\s+([^-]+)-([^)]+)\)\s+([^\s]+)[^\[]*(?:\[(.+)\])?$"#,
    dialect = Go
);

fn assert_parity(haystack: &str) {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        FixedCommandRecord.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        FixedCommandRecord
            .find(haystack)
            .map(|matched| matched.as_str()),
        reference.find(haystack).map(|matched| matched.as_str()),
        "{haystack:?}"
    );
}

#[test]
fn fixed_command_records_cover_fields_delimiters_and_unicode() {
    for haystack in [
        "",
        r#"syncthing v1 "name" (go1 linux-amd64) host"#,
        r#"syncthing   v1.2 "two words" (go1 linux amd64-x86 64) host trailing text"#,
        r#"syncthing v1 "name" (go1 linux-amd64) host [extra]"#,
        r#"syncthing v1 "name" (go1 linux-amd64) host [extra ] content]"#,
        "syncthing\u{2003}v版本\u{2009}\"名字\"\u{2003}(工具\u{2009}系统-架构)\u{2003}主机",
        "syncthing v1 \"line\nname\" (go1 left\nside-right) host",
        "syncthing v1 \"name\" (go1 linux-amd64) host [line\nbreak]",
        r#"syncthing v1 "" (go1 linux-amd64) host"#,
        r#"syncthing v "name" (go1 linux-amd64) host"#,
        r#"syncthing v1 "name" ( linux-amd64) host"#,
        r#"syncthing v1 "name" (go1 -amd64) host"#,
        r#"syncthing v1 "name" (go1 linux-) host"#,
        r#"syncthing v1 "name" (go1 linux-amd64) "#,
        r#"syncthing v1 "name" (go1 linux-amd64) host []"#,
        r#"syncthing v1 "name" (go1 linux-amd64) host [open"#,
        "before syncthing v1 \"name\" (go1 linux-amd64) host\n",
        "before syncthing v1 \"name\" (go1 linux-amd64) host [extra]\n",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn dense_and_long_failed_candidates_remain_linear() {
    let dense = "syncthingx syncthing-v syncthing  syncthing v ".repeat(8192);
    assert_parity(&dense);

    let long = format!(
        "{}syncthing v1 \"name\" (go1 linux-amd64) host [extra]",
        "a".repeat(256 * 1024)
    );
    assert_parity(&long);

    let dense_then_valid = format!(
        "{}syncthing v1 \"name\" (go1 linux-amd64) host",
        "syncthingx ".repeat(8192)
    );
    assert_parity(&dense_then_valid);
}

#[test]
fn randomized_records_match_reference() {
    let spaces = [" ", "  ", "\t", "\u{2003}"];
    let versions = ["v1", "v1.2", "v版本"];
    let names = ["name", "two words", "名"];
    let tools = ["go1", "tool", "工具"];
    let left = ["linux", "linux side", "系统"];
    let right = ["amd64", "x86 64", "架构"];
    let hosts = ["host", "host:22000", "主机"];
    let extras = ["", " trailing", " [extra]", " [two] closes]"];
    let mut state = 0x9e37_79b9u32;

    for _ in 0..512 {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let pick = |len: usize, shift: u32| ((state >> shift) as usize) % len;
        let record = format!(
            "syncthing{}{}{}\"{}\"{}({}{}{}-{}){}{}{}",
            spaces[pick(spaces.len(), 0)],
            versions[pick(versions.len(), 3)],
            spaces[pick(spaces.len(), 6)],
            names[pick(names.len(), 9)],
            spaces[pick(spaces.len(), 12)],
            tools[pick(tools.len(), 15)],
            spaces[pick(spaces.len(), 18)],
            left[pick(left.len(), 21)],
            right[pick(right.len(), 24)],
            spaces[pick(spaces.len(), 27)],
            hosts[pick(hosts.len(), 5)],
            extras[pick(extras.len(), 11)],
        );
        assert_parity(&record);

        for malformed in [
            record.replacen("syncthing", "syncthingx", 1),
            record.replacen('"', "", 1),
            record.replacen('-', "", 1),
            record.replacen(')', "", 1),
        ] {
            assert_parity(&malformed);
        }
    }
}

#[test]
fn captures_remain_on_the_generic_matcher() {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    let haystack = r#"syncthing v1 "name" (go1 linux-amd64) host [extra]"#;
    let ours = FixedCommandRecord
        .captures(haystack)
        .expect("test fixture must compile or produce the expected match");
    let theirs = reference
        .captures(haystack)
        .expect("test fixture must compile or produce the expected match");
    for group in 0..FixedCommandRecord.captures_len() {
        assert_eq!(
            ours.get(group).map(|matched| matched.as_str()),
            theirs.get(group).map(|matched| matched.as_str()),
            "group {group}"
        );
    }
}
