#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    ListeningUrl,
    r"listening on (https?://[^\s]+)",
    dialect = Go
);
regex!(
    InstallUrl,
    r"install (?P<url>https?://\S+)",
    dialect = Python
);
regex!(BareUrl, r"https?://[^\s]+", dialect = Go);
regex!(QuotedUrl, r#"https?://[^"]+"#, dialect = Rust);
regex!(
    ExtensionHost,
    r"Extension host agent listening on (.+)",
    dialect = Rust
);

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn assert_parity<R: Regex>(compiled: R, pattern: &str, haystacks: &[&str]) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for haystack in haystacks {
        assert_eq!(
            compiled.count(haystack),
            reference.find_iter(haystack).count(),
            "{pattern:?} on {haystack:?}"
        );
        assert_eq!(
            compiled
                .find_iter(haystack)
                .map(|matched| matched.as_str())
                .collect::<Vec<_>>(),
            reference
                .find_iter(haystack)
                .map(|matched| matched.as_str())
                .collect::<Vec<_>>(),
            "{pattern:?} on {haystack:?}"
        );
        let ours = compiled.captures(haystack);
        let theirs = reference.captures(haystack);
        for group in 0..compiled.captures_len() {
            assert_eq!(
                ours.as_ref()
                    .and_then(|captures| captures.get(group))
                    .map(|matched| matched.as_str()),
                theirs
                    .as_ref()
                    .and_then(|captures| captures.get(group))
                    .map(|matched| matched.as_str()),
                "{pattern:?} on {haystack:?}, group {group}"
            );
        }
    }
}

#[test]
fn short_numeric_word_prefix_guards_preserve_unicode_digits() {
    regex!(LayerField, r"\.layers\.(\d+)\.", dialect = Rust);
    regex!(BlockField, r"\.blocks\.(\d+)\.", dialect = Rust);
    for padding in [0, 7, 8, 63, 64, 65, 4096] {
        let samples = [
            "",
            ".layers.1.",
            ".layers.１２٣.",
            ".layers..",
            ".layers.1x.",
            ".layers.1.layers.2.",
            ".layers.1..layers.2.",
            ".blocks.123.",
            ".blocks.१٢.",
            ".blocks.1x.blocks.2.",
            r"\.layers\.(\d+)\.",
        ]
        .map(|sample| format!("{}{sample}", "!".repeat(padding)));
        let borrowed = samples.iter().map(String::as_str).collect::<Vec<_>>();
        assert_parity(LayerField, LayerField.as_str(), &borrowed);
        assert_parity(BlockField, BlockField.as_str(), &borrowed);
    }
}

#[test]
fn short_whitespace_phrase_guards_preserve_unicode_context() {
    regex!(
        InvalidField,
        r#""([^"]+)"\s+is not valid\s+"([^"]+)""#,
        dialect = Rust
    );
    regex!(
        UnusableField,
        r#""([^"]+)"\s+cannot be used\s+"([^"]+)""#,
        dialect = Rust
    );
    for padding in [0, 11, 12, 63, 64, 65, 4096] {
        let samples = [
            "",
            r#""one" is not valid "two""#,
            "\"界\"\u{2003}is not valid\u{a0}\"🙂\"",
            "\"one\"\nis not valid\t\"two\"",
            r#""one"is not valid "two""#,
            r#""one" is not valid"two""#,
            r#""" is not valid "two""#,
            r#""one" is not valid """#,
            r#""first" is not valid "second" "third" is not valid "fourth""#,
            r#"" is not valid " is not valid "last""#,
            r#""one" cannot be used "two""#,
            "\"one\"\u{2003}cannot be used \"two\"",
            r#""([^"]+)"\s+is not valid\s+"([^"]+)""#,
        ]
        .map(|sample| format!("{}{sample}", "!".repeat(padding)));
        let borrowed = samples.iter().map(String::as_str).collect::<Vec<_>>();
        assert_parity(InvalidField, InvalidField.as_str(), &borrowed);
        assert_parity(UnusableField, UnusableField.as_str(), &borrowed);
    }
}

#[test]
fn ascii_fenced_field_counts_preserve_overlap_and_unicode() {
    regex!(HrefField, r"<D:href>([^<]*)</D:href>", dialect = Rust);
    regex!(
        DisplayField,
        r"<D:displayname>([^<]*)</D:displayname>",
        dialect = Rust
    );
    regex!(ChatField, r"<chatusr>([^<]+)</chatusr>", dialect = Rust);
    regex!(OverlappingField, r"<<x<<([^<]*)</>", dialect = Rust);
    for padding in [0, 15, 16, 63, 64, 65, 257, 4096] {
        let samples = [
            "",
            "<D:href></D:href>",
            "<D:href>世界🙂\ntext</D:href>",
            "<D:href>a</D:href><D:href>b</D:href>",
            "<D:href>a<nope></D:href><D:href>ok</D:href>",
            "<D:href>unfinished",
            "<D:href>x</D:href",
            "<D:href><D:href>nested</D:href>",
            "<D:displayname></D:displayname>",
            "<D:displayname>é</D:displayname>",
            "<chatusr></chatusr>",
            "<chatusr>é</chatusr>",
            "<chatusr>x</chatusr><chatusr>y</chatusr>",
            "<chatusr>bad<chatusr>ok</chatusr>",
            "<<x<<x<<text</>",
            "<<x<<</>",
            "<<x<<x</><<x<<y</>",
            "<D:href>([^<]*)</D:href>",
        ]
        .map(|sample| format!("{}{sample}", "!".repeat(padding)));
        let borrowed = samples.iter().map(String::as_str).collect::<Vec<_>>();
        assert_parity(HrefField, HrefField.as_str(), &borrowed);
        assert_parity(DisplayField, DisplayField.as_str(), &borrowed);
        assert_parity(ChatField, ChatField.as_str(), &borrowed);
        assert_parity(OverlappingField, OverlappingField.as_str(), &borrowed);
    }
}

#[test]
fn folded_field_separator_guards_preserve_whitespace_and_offsets() {
    regex!(
        PhoneField,
        r#"(?i)"areaPhoneId"\s*:\s*"\+([0-9]+)""#,
        dialect = Rust
    );
    regex!(
        AccountField,
        r##"(?i)"accountId"\s*:\s*"#[0-9]+""##,
        dialect = Rust
    );
    for padding in [0, 31, 63, 64, 65, 4096] {
        let samples = [
            "",
            r#""areaPhoneId":"+123""#,
            r#""AREAPHONEID" : "+456" "areaPhoneId":"+7""#,
            "\"areaPhoneId\"\u{2003}:\n\"+123\"",
            r#""areaPhoneId":"+""#,
            r#""areaPhoneId":"\+123""#,
            r#""areaPhoneId":"+１２３""#,
            r#""areaPhoneId":"+12x" "areaPhoneId":"+34""#,
            r##""accountId":"#123""##,
            r##""ACCOUNTID" : "#7" "accountId":"#8""##,
            r#""accountId":"123""#,
            r#"(?i)"areaPhoneId"\s*:\s*"\+([0-9]+)""#,
        ]
        .map(|sample| format!("{}{sample}", "!".repeat(padding)));
        let borrowed = samples.iter().map(String::as_str).collect::<Vec<_>>();
        assert_parity(PhoneField, PhoneField.as_str(), &borrowed);
        assert_parity(AccountField, AccountField.as_str(), &borrowed);
    }
}

#[test]
fn fixed_width_fields_preserve_suffix_bounds_and_nonoverlapping_counts() {
    regex!(FixedSuffix, r"[D-J]{28}END!", dialect = Rust);
    regex!(OtherSuffix, r"[!#%]{34}stop", dialect = Rust);
    let mut cases = vec![String::new(), "END!END!".to_owned()];
    for length in [0, 1, 27, 28, 29, 34, 64, 4096] {
        let field = "D".repeat(length);
        cases.push(format!("{field}END!"));
        cases.push(format!("\u{3a9}{field}END!"));
        cases.push(format!("{field}END!{field}END!"));
        cases.push(format!("{field}END!END!{field}END!"));
        cases.push(format!("{field}END"));
        cases.push(format!("{}END!", "E".repeat(length)));
    }
    let borrowed = cases.iter().map(String::as_str).collect::<Vec<_>>();
    assert_parity(FixedSuffix, FixedSuffix.as_str(), &borrowed);

    let field = "!".repeat(34);
    let cases = [
        "stop".to_owned(),
        format!("{field}stop{field}stop"),
        format!("\u{1f600}{field}stop"),
        format!("{}stop", "!".repeat(33)),
        format!("{}stop", "!".repeat(4096)),
    ];
    let borrowed = cases.iter().map(String::as_str).collect::<Vec<_>>();
    assert_parity(OtherSuffix, OtherSuffix.as_str(), &borrowed);
}

#[test]
fn url_tails_preserve_optional_scheme_and_unicode_whitespace() {
    let cases = [
        "",
        "listening on (http://example.test)",
        "listening on (https://例.example/δ)",
        "listening on (https://example.test/path rest",
        "listening on (https://example.test/path\u{2003}rest",
        "listening on (http://",
        "listening on (ftp://example.test)",
        "listening on (httpsx://example.test)",
        "listening on (http://one) listening on (https://two)",
    ];
    assert_parity(ListeningUrl, r"listening on (https?://[^\s]+)", &cases);

    let install_cases = [
        "",
        "install http://example.test",
        "install https://例.example/δ",
        "install https://example.test\nnext",
        "install https://example.test\u{2003}next",
        "install http://",
        "install ftp://example.test",
        "install http://one install https://two",
    ];
    assert_parity(InstallUrl, r"install (?P<url>https?://\S+)", &install_cases);
}

#[test]
fn dot_tail_preserves_newline_and_nonempty_semantics() {
    assert_parity(
        ExtensionHost,
        r"Extension host agent listening on (.+)",
        &[
            "",
            "Extension host agent listening on address",
            "Extension host agent listening on адрес 世界",
            "Extension host agent listening on ",
            "Extension host agent listening on first\nsecond",
            "Extension host agent listening on one Extension host agent listening on two",
        ],
    );
}

#[test]
fn dense_false_prefixes_preserve_parity() {
    let listening = "listening on (ftp://x listening on (httpsx://y ".repeat(4_096);
    assert_parity(
        ListeningUrl,
        r"listening on (https?://[^\s]+)",
        &[&listening],
    );
    let install = "install ftp://x install httpsx://y ".repeat(4_096);
    assert_parity(InstallUrl, r"install (?P<url>https?://\S+)", &[&install]);
}

#[test]
fn rarer_suffix_searches_preserve_parity() {
    let fixed = [
        "",
        "http://",
        "http:// https://x",
        "hhttp://x",
        "httphttps://x",
        "httpshttp://x",
        "https://ahttps://b",
        "https://例.example/δ\u{2003}http://b",
        "http://\"https://c\"",
        "://x http:/ https:/x",
    ];
    let dense = "https".repeat(1_700);
    let mut haystacks = fixed.map(str::to_owned).to_vec();
    haystacks.push(dense.clone() + "://x");
    haystacks.push(dense);
    let alphabet = [
        "http", "https", "h", "s", ":", "/", "://", " ", "\"", "x", "é", "\u{2003}",
    ];
    let mut state = 0x9e37_79b9_u32;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state as usize
    };
    for _ in 0..400 {
        let len = next() % 24;
        let haystack = (0..len)
            .map(|_| alphabet[next() % alphabet.len()])
            .collect::<String>();
        haystacks.push(haystack);
    }
    let haystacks = haystacks.iter().map(String::as_str).collect::<Vec<_>>();
    assert_parity(BareUrl, r"https?://[^\s]+", &haystacks);
    assert_parity(QuotedUrl, r#"https?://[^"]+"#, &haystacks);
}
