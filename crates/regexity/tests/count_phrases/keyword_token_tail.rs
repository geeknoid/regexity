#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const FN_PATTERN: &str = r"fn\s+(\w+)";
const MOD_PATTERN: &str = r"mod\s+(\w+)";
const SSH_PATTERN: &str = r"ssh\s+(?:-\w+\s+\S+\s+)*(?:\S+@)?([a-zA-Z0-9][\w.-]+)";

regex!(FunctionName, r"fn\s+(\w+)", dialect = Rust);
regex!(ModuleName, r"mod\s+(\w+)", dialect = Rust);
regex!(
    SshCommand,
    r"ssh\s+(?:-\w+\s+\S+\s+)*(?:\S+@)?([a-zA-Z0-9][\w.-]+)",
    dialect = Rust
);

fn assert_parity(matcher: &impl Regex, pattern: &str, haystack: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        matcher.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        matcher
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
fn keyword_word_tails_preserve_unicode_and_non_overlap() {
    for haystack in [
        "",
        "fn main",
        "mod tests",
        "prefix fn\u{2003}Δοκιμή",
        "prefix mod\u{00a0}变量",
        "fn",
        "fn ",
        "mod-name",
        "fn-name",
        "fn first fn second",
        "fn fn name",
        "fnfn name",
        "modmod name",
        "define fn_name",
    ] {
        assert_parity(&FunctionName, FN_PATTERN, haystack);
        assert_parity(&ModuleName, MOD_PATTERN, haystack);
    }
    let dense_false = "fnx ".repeat(4096);
    assert_parity(&FunctionName, FN_PATTERN, &dense_false);
    assert_parity(&ModuleName, MOD_PATTERN, &dense_false);

    assert_eq!(
        FunctionName
            .captures("prefix fn Δοκιμή")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("Δοκιμή")
    );
}

#[test]
fn command_token_grammar_preserves_options_users_and_unicode() {
    for haystack in [
        "ssh host",
        "ssh user@host.example",
        "ssh -p 22 host",
        "ssh -o StrictHostKeyChecking=no user@host",
        "ssh -p 22 -i key.pem user@host",
        "ssh\u{2003}-p\u{2003}22\u{2003}host",
        "ssh\u{2003}-Δ\u{00a0}値\u{2003}user@host",
        "ssh χρήστης@host.例",
        "ssh user@host-Δ",
        "ssh user@bad@host.example",
        "ssh",
        "ssh ",
        "ssh -p host",
        "ssh - 22 host",
        "ssh -p 22 ",
        "ssh -p\u{2003}\u{2003}host",
        "ssh user@",
        "ssh @host",
        "ssh x",
        "prefix ssh host suffix",
        "ssh -p 22",
        "ssh first ssh second",
        "ssh hostssh host",
    ] {
        assert_parity(&SshCommand, SSH_PATTERN, haystack);
    }
    let dense_false = "ssh -p ".repeat(16 * 1024);
    assert_parity(&SshCommand, SSH_PATTERN, &dense_false);

    let reference = regex::Regex::new(SSH_PATTERN)
        .expect("test fixture must compile or produce the expected match");
    let haystack = "ssh -p 22 χρήστης@host.例";
    assert_eq!(
        SshCommand
            .captures(haystack)
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        reference
            .captures(haystack)
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str())
    );
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "the pseudo-random test sampler deliberately uses the low pointer-width bits"
)]
#[test]
fn command_token_grammar_randomized_parity() {
    let reference = regex::Regex::new(SSH_PATTERN)
        .expect("test fixture must compile or produce the expected match");
    let alphabet = [
        "s", "h", " ", "-", "p", "@", ".", "a", "1", "Δ", "\u{2003}", "!",
    ];
    let mut state = 0x5eed_u64;
    let mut haystack = String::new();
    for _ in 0..10_000 {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        haystack.clear();
        for _ in 0..(state as usize % 80) {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            haystack.push_str(alphabet[state as usize % alphabet.len()]);
        }
        assert_eq!(
            SshCommand.count(&haystack),
            reference.find_iter(&haystack).count(),
            "{haystack:?}"
        );
    }
}
