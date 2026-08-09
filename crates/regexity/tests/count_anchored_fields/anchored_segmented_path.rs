#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    ShellPath,
    r"^/?([\w\.-]+/)*(bash|zsh|fish)$",
    dialect = Python
);
regex!(
    StrictShellPath,
    r"^/?(?:[\w\.-]+/)*(?:bash|zsh|fish)\z",
    dialect = Rust
);

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn assert_parity<R: Regex>(compiled: R, pattern: &str, haystack: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        compiled.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        compiled.find(haystack).map(|matched| matched.range()),
        reference.find(haystack).map(|matched| matched.range()),
        "{haystack:?}"
    );
}

#[test]
fn roots_segments_unicode_and_invalid_empties_match_reference() {
    let pattern = r"^/?([\w\.-]+/)*(bash|zsh|fish)\z";
    for haystack in [
        "bash",
        "/bash",
        "usr/bin/bash",
        "/usr/local/bin/zsh",
        "one.two-three/fish",
        "/δ/魚_2/bash",
        "//bash",
        "/foo//bash",
        "foo/",
        "/foo/bar/",
        "/foo/bar/sh",
        "/foo@bar/bash",
        "x/usr/bin/bash",
    ] {
        assert_parity(ShellPath, pattern, haystack);
    }
}

#[test]
fn end_z_accepts_only_one_final_newline() {
    for (haystack, expected) in [
        ("bash\n", Some("bash")),
        ("/usr/bin/fish\n", Some("/usr/bin/fish")),
        ("bash\n\n", None),
        ("/usr/bin/fish\nnext", None),
    ] {
        assert_eq!(
            ShellPath.find(haystack).map(|matched| matched.as_str()),
            expected
        );
        assert_eq!(ShellPath.count(haystack), usize::from(expected.is_some()));
    }
    assert_eq!(StrictShellPath.count("bash\n"), 0);
}

#[test]
fn captures_and_long_paths_preserve_generic_matching() {
    let haystack = "/α/one.two/a-b/fish";
    let captures = ShellPath
        .captures(haystack)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "a-b/"
    );
    assert_eq!(
        captures
            .get(2)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "fish"
    );

    let long = format!("/{}bash", "segment-1.δ/".repeat(8_192));
    assert_parity(ShellPath, r"^/?([\w\.-]+/)*(bash|zsh|fish)\z", &long);
}

#[test]
fn randomized_paths_match_reference() {
    let pattern = r"^/?([\w\.-]+/)*(bash|zsh|fish)\z";
    let atoms = ["a", "Z", "7", "_", ".", "-", "δ", "魚"];
    let terminals = ["bash", "zsh", "fish", "sh", "BASH"];
    let mut state = 0x9e37_79b9_u32;
    for case in 0..512 {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let mut path = String::new();
        if state & 1 != 0 {
            path.push('/');
        }
        let segments = (state as usize >> 4) % 7;
        for segment in 0..segments {
            let width = ((state as usize >> (segment % 16)) % 5) + 1;
            for offset in 0..width {
                path.push_str(atoms[(state as usize + segment + offset) % atoms.len()]);
            }
            path.push('/');
        }
        path.push_str(terminals[(state as usize + case) % terminals.len()]);
        if case % 11 == 0 {
            path.insert(path.find('/').unwrap_or(0), '@');
        } else if case % 17 == 0 {
            path.insert(path.rfind('/').unwrap_or(0), '/');
        }
        assert_parity(ShellPath, pattern, &path);
    }
}
