#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    BlobUrl,
    r"^https?://(?:www\.)?gitlab\.com/.*/blob/.*",
    dialect = Rust
);
regex!(
    OtherMarkerUrl,
    r"^abx?://(?:pre\.)?example\.test/[^#]*/item/[^#]*",
    dialect = Rust
);
regex!(
    CapturedBlobUrl,
    r"^(http)(s)?://(www\.)?(gitlab\.com/)(.*?)(/blob/)(.*?)",
    dialect = Rust
);
regex!(
    BoundedBlobUrl,
    r"^https?://(?:www\.)?gitlab\.com/.{0,4}/blob/.*",
    dialect = Rust
);
regex!(
    PositiveBlobTail,
    r"^https?://(?:www\.)?gitlab\.com/.*/blob/.+",
    dialect = Rust
);
regex!(
    EndBlobUrl,
    r"^https?://(?:www\.)?gitlab\.com/.*/blob/.*$",
    dialect = Rust
);
regex!(
    MultilineBlobUrl,
    r"(?m)^https?://(?:www\.)?gitlab\.com/.*/blob/.*",
    dialect = Rust
);
regex!(
    AmbiguousBlobPrefix,
    r"^ab?bc/[^#]*/item/[^#]*",
    dialect = Rust
);

pub(crate) fn url_blob_string_screens() -> usize {
    let alphabet = ["a", "/", "b", ".", "#", "界", "\n", " "];
    let mut samples = Vec::new();
    for length in 0..=4 {
        for mut index in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[index % alphabet.len()]);
                index /= alphabet.len();
            }
            for (prefix, suffix) in [
                ("", ""),
                ("http://gitlab.com/", "/blob/x"),
                ("https://www.gitlab.com/", "/blob/"),
                ("abx://pre.example.test/", "/item/界"),
                ("abc/", "/item/"),
            ] {
                samples.push(format!("{prefix}{text}{suffix}"));
            }
        }
    }
    for length in [0, 1, 7, 31, 32, 33, 112, 256, 257, 511, 512, 1024, 4096] {
        for text in [
            format!("http://gitlab.com/{}/blob/x", "a".repeat(length)),
            format!("https://www.gitlab.com/{}/blob/", "界".repeat(length)),
            format!("http://gitlab.com/{}", "a".repeat(length)),
            format!("http://gitlab.com/{}/blob/x", "\n".repeat(length)),
            format!("http://gitlab.com//blob/{}", "a".repeat(length)),
            format!("http://gitlab.com/{}", "/blob/".repeat(length)),
            format!("ab://example.test/{}/item/x", "a".repeat(length)),
            format!("abx://pre.example.test/{}/item/", "界".repeat(length)),
            format!("ab://example.test/{}/item/x", "#".repeat(length)),
            format!("xhttp://gitlab.com/{}/blob/x", "a".repeat(length)),
            format!("\nhttp://gitlab.com/{}/blob/x", "a".repeat(length)),
            format!("http://gitlab.com/{}/blob/\nignored", "a".repeat(length)),
            format!("abbc/{}/item/", "a".repeat(length)),
            format!("abc/{}/item/", "a".repeat(length)),
            format!("http://gitlab.com/{}/blo", "a".repeat(length)),
            format!("http://gitlab.com/{}/blobx/", "a".repeat(length)),
            format!(
                "http://gitlab.com//blob/{}\n/blob/ignored",
                "界".repeat(length)
            ),
            format!("http://gitlab.com/\n{}/blob/x", "a".repeat(length)),
            format!("http://gitlab.com/\n{}", "a".repeat(length)),
            format!("http://gitlab.com//blo{}", "a".repeat(length)),
            format!(
                "ab://example.test//item/{}#/item/ignored",
                "界".repeat(length)
            ),
            format!("ab://example.test/#{}/item/x", "a".repeat(length)),
            format!("ab://example.test/#{}", "a".repeat(length)),
            format!("https://www.gitlab.com//blob/{}", "/blob/".repeat(length)),
        ] {
            samples.push(text);
        }
    }
    for text in [
        "",
        "h",
        "http://gitlab.com//blob/",
        "https://gitlab.com//blob/",
        "http://www.gitlab.com//blob/",
        "https://www.gitlab.com//blob/",
        "http://gitlab.com/a\n/blob/x",
        "http://gitlab.com//blob/\nx",
        "http://gitlab.com/a/blob/x/blob/y",
        "http://gitlab.com/blob/",
        "ab://example.test//item/",
        "abx://pre.example.test//item/",
        "ab://example.test/a#/item/x",
        "ab://example.test//item/#x",
        "abc//item/",
        "abbc//item/",
    ] {
        samples.push(text.to_owned());
    }
    string_screens(BlobUrl, &samples)
        + string_screens(OtherMarkerUrl, &samples)
        + string_screens(CapturedBlobUrl, &samples)
        + string_screens(BoundedBlobUrl, &samples)
        + string_screens(PositiveBlobTail, &samples)
        + string_screens(EndBlobUrl, &samples)
        + string_screens(MultilineBlobUrl, &samples)
        + string_screens(AmbiguousBlobPrefix, &samples)
}

#[test]
fn anchored_url_markers_preserve_spans_and_prefix_priority() {
    assert_eq!(url_blob_string_screens(), 189_864);
}

regex!(
    IdentifierList,
    r"^(?:[(]\s*)?[a-zA-Z_]\w*(?:\s*,\s*[a-zA-Z_]\w*)*(?:\s*[)])?$",
    dialect = Rust
);
regex!(
    AsciiIdentifierList,
    r"^(?:\[[ \t]*)?[a-c_][a-c0-9_]*(?:[ \t]*;[ \t]*[a-c_][a-c0-9_]*)*(?:[ \t]*\])?$",
    dialect = Rust
);
regex!(
    LazyIdentifierList,
    r"^(?:[(]\s*?)?[a-zA-Z_]\w*?(?:\s*?,\s*?[a-zA-Z_]\w*?)*(?:\s*?[)])?$",
    dialect = Rust
);
regex!(
    CapturedIdentifierList,
    r"^([(]\s*)?([a-zA-Z_])(\w*)(\s*,\s*[a-zA-Z_]\w*)*(\s*[)])?$",
    dialect = Rust
);
regex!(
    BoundedIdentifierList,
    r"^(?:[(]\s*)?[a-zA-Z_]\w{0,4}(?:\s*,\s*[a-zA-Z_]\w{0,4})*(?:\s*[)])?$",
    dialect = Rust
);
regex!(
    OverlappingIdentifierList,
    r"^(?:[(]\s*)?[a-zA-Z_][\w,]*(?:\s*,\s*[a-zA-Z_][\w,]*)*(?:\s*[)])?$",
    dialect = Rust
);
regex!(
    MixedIdentifierList,
    r"^(?:[(]\s*)?[a-zA-Z_]\w*(?:\s*,\s*[a-z]\w*)*(?:\s*[)])?$",
    dialect = Rust
);
regex!(
    MultilineIdentifierList,
    r"(?m)^(?:[(]\s*)?[a-zA-Z_]\w*(?:\s*,\s*[a-zA-Z_]\w*)*(?:\s*[)])?$",
    dialect = Rust
);

pub(crate) fn identifier_list_string_screens() -> usize {
    let alphabet = ["a", "0", "(", ")", ",", " ", "界", "\n"];
    let mut samples = Vec::new();
    for length in 0..=4 {
        for mut index in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[index % alphabet.len()]);
                index /= alphabet.len();
            }
            for (prefix, suffix) in [("", ""), ("(", ")"), ("a,", ""), ("[a;", "]"), ("a", " )")] {
                samples.push(format!("{prefix}{text}{suffix}"));
            }
        }
    }
    for length in [0, 1, 7, 31, 32, 33, 112, 256, 257, 511, 512, 1024, 4096] {
        for text in [
            format!("a{}", "a".repeat(length)),
            format!("a{}", "界".repeat(length)),
            format!("({}a", " ".repeat(length)),
            format!("a{})", " ".repeat(length)),
            format!("a{}", " ".repeat(length)),
            format!("a{}, b", " ".repeat(length)),
            format!("a,{}b", "\u{2003}".repeat(length)),
            format!("({}a)", "\u{2003}".repeat(length)),
            format!("a{})", "\u{2003}".repeat(length)),
            format!("(a{})", ", b".repeat(length)),
            format!("[a{}]", "; b".repeat(length)),
            format!("a{},", "a".repeat(length)),
            format!("a{}, )", "a".repeat(length)),
            format!("a{}) ", "a".repeat(length)),
            format!("a{}\n", "a".repeat(length)),
            format!("(a{}", "a".repeat(length)),
            format!("aa{}界, b)", "a".repeat(length)),
            format!("aa{}!, b)", "a".repeat(length)),
            format!("(  {}\u{2003}a)", " ".repeat(length)),
            format!("a  {}\u{2003})", " ".repeat(length)),
            format!("aa{}, b\u{0301}, c)", "a".repeat(length)),
            format!("[aa{}; b; c]", "a".repeat(length)),
            format!("aa{}, {}", "a".repeat(length), "b, ".repeat(8)),
            format!("(  {}a, b)", "\u{2003}".repeat(length)),
        ] {
            samples.push(text);
        }
    }
    for text in [
        "",
        "a",
        "(",
        ")",
        "(a",
        "a)",
        "(a)",
        "a ",
        "a )",
        "( a",
        "( a )",
        "a,",
        "a, ",
        "a,)",
        "a, )",
        "a,,b",
        "a,b",
        "a , b",
        "a界",
        "界a",
        "a\u{0301}",
        "( \u{2003}a, b\u{2003})",
        "[a",
        "a]",
        "[a]",
        "a ; b",
        "a;]",
        "a )x",
    ] {
        samples.push(text.to_owned());
    }
    string_screens(IdentifierList, &samples)
        + string_screens(AsciiIdentifierList, &samples)
        + string_screens(LazyIdentifierList, &samples)
        + string_screens(CapturedIdentifierList, &samples)
        + string_screens(BoundedIdentifierList, &samples)
        + string_screens(OverlappingIdentifierList, &samples)
        + string_screens(MixedIdentifierList, &samples)
        + string_screens(MultilineIdentifierList, &samples)
}

#[test]
fn identifier_lists_preserve_independent_delimiters_and_spacing() {
    assert_eq!(identifier_list_string_screens(), 189_960);
}

regex!(
    PathFields,
    r"^([-.\w]+)/([-.\w]+)/([^@]+\.ya?ml)@(.+)$",
    dialect = Rust
);
regex!(
    AsciiPathFields,
    r"^([a-c0-9_]+)/([a-c0-9_]+)/([^#]+\.to?m)#([^\n]+)$",
    dialect = Rust
);
regex!(
    LazyPathFields,
    r"^(\w+?)/(\w+?)/([^@]+?\.ya??ml)@(.+?)$",
    dialect = Rust
);
regex!(
    ThreePathFields,
    r"^([a-c]+)/([a-c]+)/([a-c]+)/([^#]+(\.tom|\.cfg))#([^#]+)$",
    dialect = Rust
);
regex!(
    BoundedPathFields,
    r"^(\w{1,4})/(\w{1,4})/([^@]+\.yaml)@(.+)$",
    dialect = Rust
);
regex!(
    OverlappingPathFields,
    r"^([\w/]+)/([\w/]+)/([^@]+\.yaml)@(.+)$",
    dialect = Rust
);
regex!(
    MixedPathFields,
    r"^(\w+)/([a-z]+)/([^@]+\.yaml)@(.+)$",
    dialect = Rust
);
regex!(
    MultilinePathFields,
    r"(?m)^(\w+)/(\w+)/([^@]+\.yaml)@(.+)$",
    dialect = Rust
);

pub(crate) fn path_fields_string_screens() -> usize {
    let alphabet = ["a", "/", ".", "@", "#", "x", "界", "\n"];
    let mut samples = Vec::new();
    for length in 0..=4 {
        for mut index in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[index % alphabet.len()]);
                index /= alphabet.len();
            }
            for (prefix, suffix) in [
                ("", ""),
                ("", "/b/c.yaml@x"),
                ("a/b/", ".yml@x"),
                ("a/b/", ".tom#x"),
                ("a/b/c/", ".cfg#x"),
            ] {
                samples.push(format!("{prefix}{text}{suffix}"));
            }
        }
    }
    for length in [0, 1, 7, 31, 32, 33, 112, 256, 257, 511, 512, 1024, 4096] {
        for text in [
            format!("a{}/b/c.yaml@x", "a".repeat(length)),
            format!("a{}/b/c.yaml@x", "界".repeat(length)),
            format!("a/b/c{}.yaml@x", "a".repeat(length)),
            format!("a/b/c{}.yml@x", "a/".repeat(length)),
            format!("a/b/c.yaml@x{}", "x".repeat(length)),
            format!("a/b/c{}.yamlx@x", "a".repeat(length)),
            format!("a/b/c{}.tom#x", "a".repeat(length)),
            format!("a/b/c.tom#x{}", "x".repeat(length)),
            format!("a/b/c/{}.cfg#x", "a".repeat(length + 1)),
            format!("a/b/c{}.yaml@x\n", "a".repeat(length)),
            format!("a/b/c{}.yaml@x@x", "a".repeat(length)),
            format!("a/b/c{}.yaml@", "a".repeat(length)),
            format!("aa{}界/b/c.yaml@x", "a".repeat(length)),
            format!("aa{}!/b/c.yaml@x", "a".repeat(length)),
            format!("aa/b/c{}.yaml@x", "a".repeat(length)),
            format!("aa{}/b/c.tom#x", "a".repeat(length)),
        ] {
            samples.push(text);
        }
    }
    for text in [
        "a/b/c.yaml@x",
        "a/b/c.yml@x",
        "a/b/.yaml@x",
        "a/b/.yml@x",
        "a/b/界.yaml@x",
        "a/b/c.yaml@",
        "a/b/c.yaml@界",
        "a/b/c.yaml@x\n",
        "a/b/c\nyaml@x",
        "a/b/c\n.yaml@x",
        "a/b/c@d.yaml@x",
        "a/b/c.yaml@x@x",
        "a/b/c.yamlx@x",
        "a//c.yaml@x",
        "/b/c.yaml@x",
        "a/b/c.tom#x",
        "a/b/c.tm#x",
        "a/b/c.tom#",
        "a/b/c/d.cfg#x",
        "a/b/c/.cfg#x",
    ] {
        samples.push(text.to_owned());
    }
    string_screens(PathFields, &samples)
        + string_screens(AsciiPathFields, &samples)
        + string_screens(LazyPathFields, &samples)
        + string_screens(ThreePathFields, &samples)
        + string_screens(BoundedPathFields, &samples)
        + string_screens(OverlappingPathFields, &samples)
        + string_screens(MixedPathFields, &samples)
        + string_screens(MultilinePathFields, &samples)
}

#[test]
fn path_fields_preserve_exact_endings_and_captures() {
    assert_eq!(path_fields_string_screens(), 189_064);
}

regex!(
    HeadedSegments,
    r"\A((::)?[a-z]\w*)(::[a-z]\w*)*\z",
    dialect = Rust
);
regex!(
    AsciiHeadedSegments,
    r"^((/)?[A-C][A-C0-9_]*)(/[A-C][A-C0-9_]*)*$",
    dialect = Rust
);
regex!(
    LazyHeadedSegments,
    r"^((::)??[a-z]\w*?)(::[a-z]\w*?)*?$",
    dialect = Rust
);
regex!(
    PlainHeadedSegments,
    r"^([a-z]\w*)(::[a-z]\w*)*$",
    dialect = Rust
);
regex!(
    BoundedHeadedSegments,
    r"^((::)?[a-z]\w{0,4})(::[a-z]\w{0,4})*$",
    dialect = Rust
);
regex!(
    OverlappingHeadedSegments,
    r"^((::)?[a-z][\w:]*)(::[a-z][\w:]*)*$",
    dialect = Rust
);
regex!(
    MixedHeadedSegments,
    r"^((::)?[a-z]\w*)(::[A-Z]\w*)*$",
    dialect = Rust
);
regex!(
    MultilineHeadedSegments,
    r"(?m)^((::)?[a-z]\w*)(::[a-z]\w*)*$",
    dialect = Rust
);

pub(crate) fn headed_segments_string_screens() -> usize {
    let alphabet = ["a", "A", "0", "_", ":", "/", "界", "\n"];
    let mut samples = Vec::new();
    for length in 0..=4 {
        for mut index in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[index % alphabet.len()]);
                index /= alphabet.len();
            }
            for (prefix, suffix) in [
                ("", ""),
                ("a", ""),
                ("::a", "::b"),
                ("/A", "/B"),
                ("a", "::A"),
            ] {
                samples.push(format!("{prefix}{text}{suffix}"));
            }
        }
    }
    for length in [0, 1, 7, 31, 32, 33, 112, 256, 257, 511, 512, 1024, 4096] {
        for text in [
            format!("a{}", "0".repeat(length)),
            format!("::a{}", "_".repeat(length)),
            format!("a{}", "界".repeat(length)),
            format!("a{}", "::b0".repeat(length)),
            format!("a{}!", "0".repeat(length)),
            format!("a{}::", "0".repeat(length)),
            format!("a{}::0", "0".repeat(length)),
            format!("A{}", "0".repeat(length)),
            format!("/A{}", "_".repeat(length)),
            format!("A{}", "/B0".repeat(length)),
            format!("a{}::b界", "_".repeat(length)),
            format!("a{}::B0", "_".repeat(length)),
        ] {
            samples.push(text);
        }
    }
    for text in [
        "",
        "a",
        "::a",
        "a::b",
        "::a::b",
        "a:",
        "a:::b",
        "a::::b",
        "::::a",
        "a::0",
        "a::界",
        "a界::b١",
        "a\u{301}::b\u{200c}",
        "a\n",
        "\na::b",
        "a::b\n",
        "a::b!",
        "/A/B",
        "A//B",
        "A/B/",
    ] {
        samples.push(text.to_owned());
    }
    string_screens(HeadedSegments, &samples)
        + string_screens(AsciiHeadedSegments, &samples)
        + string_screens(LazyHeadedSegments, &samples)
        + string_screens(PlainHeadedSegments, &samples)
        + string_screens(BoundedHeadedSegments, &samples)
        + string_screens(OverlappingHeadedSegments, &samples)
        + string_screens(MixedHeadedSegments, &samples)
        + string_screens(MultilineHeadedSegments, &samples)
}

#[test]
fn headed_segments_preserve_captures_and_optional_leading_separator() {
    assert_eq!(headed_segments_string_screens(), 188_648);
}

regex!(
    SqlKeywordTail,
    r"^\s*(create|alter|truncate|drop)\s",
    dialect = Rust
);
regex!(
    AsciiSqlKeywordTail,
    r"(?-u:^\s*(create|alter|truncate|drop)\s)",
    dialect = Rust
);
regex!(LazyKeywordTail, r"^\s*?(a|ab|工具)\s", dialect = Rust);
regex!(
    LetterKeywordTail,
    r"^[é ]*(a|ab|工具|界)[bc]",
    dialect = Rust
);
regex!(NegativeKeywordTail, r"^[ ]*(a|ab)[^c]", dialect = Rust);
regex!(OverlappingKeywordTail, r"^[ a]*(a|ab)c", dialect = Rust);
regex!(BoundedKeywordTail, r"^[ ]{0,4}(a|ab)c", dialect = Rust);
regex!(MultilineKeywordTail, r"(?m)^[ ]*(a|ab)c", dialect = Rust);

pub(crate) fn keyword_tail_string_screens() -> usize {
    let alphabet = [" ", "\t", "a", "b", "c", "x", "é", "界"];
    let mut samples = Vec::new();
    for length in 0..=4 {
        for mut index in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[index % alphabet.len()]);
                index /= alphabet.len();
            }
            for (prefix, suffix) in [
                ("", ""),
                ("", "create "),
                ("", "abc"),
                (" ", "工具b"),
                ("é", "界c"),
            ] {
                samples.push(format!("{prefix}{text}{suffix}"));
            }
        }
    }
    for length in [0, 1, 7, 31, 32, 33, 112, 256, 257, 511, 512, 1024, 4096] {
        for prefix in [
            " ".repeat(length),
            "\t".repeat(length),
            "\u{2003}".repeat(length),
            format!("{}\u{2003}{}", " ".repeat(length), "\t".repeat(length)),
            "é ".repeat(length),
        ] {
            for suffix in [
                "create ", "alter\t", "ab c", "abc", "工具b", "界c", "a界", "",
            ] {
                samples.push(format!("{prefix}{suffix}"));
            }
        }
    }
    for text in [
        "a",
        "ab",
        "abc",
        "ac",
        "abb",
        "a界",
        "工具b",
        "工具 ",
        "é界c",
        "é工具b",
        " create\n",
        " create\u{2003}",
        "\ncreate ",
        "create Xcreate ",
        "abcbc",
        "aaaaabc",
    ] {
        samples.push(text.to_owned());
    }
    string_screens(SqlKeywordTail, &samples)
        + string_screens(AsciiSqlKeywordTail, &samples)
        + string_screens(LazyKeywordTail, &samples)
        + string_screens(LetterKeywordTail, &samples)
        + string_screens(NegativeKeywordTail, &samples)
        + string_screens(OverlappingKeywordTail, &samples)
        + string_screens(BoundedKeywordTail, &samples)
        + string_screens(MultilineKeywordTail, &samples)
}

#[test]
fn keyword_tails_preserve_prefix_stops_and_unicode_units() {
    assert_eq!(keyword_tail_string_screens(), 191_528);
}

regex!(
    CommandBoundary,
    r"^\s*(ls|cd|pwd|cat|head|tail|echo|grep|rg|find|which|wc|sed|awk|sleep|mkdir|rm|cp|mv|chmod|export|source|touch|open|printf)\b",
    dialect = Rust
);
regex!(
    AsciiCommandBoundary,
    r"^[ \t]*(get|put|list|copy|move|read|write|show|print|check|build|clean)\b",
    dialect = Rust
);
regex!(
    LazyCommandBoundary,
    r"^\s*?(cat|cats|cd|printf)\b",
    dialect = Rust
);
regex!(
    BoundedCommandBoundary,
    r"^\s{0,4}(cat|cats|cd|printf)\b",
    dialect = Rust
);
regex!(
    MultilineCommandBoundary,
    r"(?m)^\s*(cat|cats|cd|printf)\b",
    dialect = Rust
);
regex!(
    OverlappingCommandBoundary,
    r"^[ c]*(cat|cats|cd|printf)\b",
    dialect = Rust
);
regex!(
    AsciiWordCommandBoundary,
    r"(?-u:^[ \t]*(cat|cats|cd|printf)\b)",
    dialect = Rust
);

pub(crate) fn keyword_boundary_string_screens() -> usize {
    let alphabet = [" ", "c", "a", "t", "s", "x", "\n", "界"];
    let mut samples = Vec::new();
    for length in 0..=4 {
        for mut index in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[index % alphabet.len()]);
                index /= alphabet.len();
            }
            for (prefix, suffix) in [("", ""), ("cat", ""), ("check", ""), ("", "cat!")] {
                samples.push(format!("{prefix}{text}{suffix}"));
            }
        }
    }
    for length in [0, 1, 7, 31, 32, 33, 112, 256, 257, 511, 512, 1024, 4096] {
        for text in [
            format!("{}printf!", " ".repeat(length)),
            format!("{}printf!", "\u{2003}".repeat(length)),
            format!("{}printfx", " ".repeat(length)),
            format!("{}printf界", " ".repeat(length)),
            format!("printf!{}", "x".repeat(length)),
            " ".repeat(length),
            format!("{}check!", " ".repeat(length)),
            format!("{}checkx", " ".repeat(length)),
            format!("{}cats!", " ".repeat(length)),
            format!("{}cat\u{301}", " ".repeat(length)),
            format!("{}cat\u{200c}", " ".repeat(length)),
            format!("{}cat\u{200d}", " ".repeat(length)),
        ] {
            samples.push(text);
        }
    }
    for text in [
        "cat",
        "cats",
        "catsx",
        "cat!",
        "cat_",
        "cat1",
        "cat界",
        "cat١",
        "cat\u{301}",
        "cat\u{200c}",
        "cat\u{200d}",
        "cat\u{a0}",
        "cat\n",
        "cat!cat!",
        "\ncat!",
        "ccat!",
        "check",
        "check界",
        "printf",
        "printf!",
    ] {
        samples.push(text.to_owned());
    }
    string_screens(CommandBoundary, &samples)
        + string_screens(AsciiCommandBoundary, &samples)
        + string_screens(LazyCommandBoundary, &samples)
        + string_screens(BoundedCommandBoundary, &samples)
        + string_screens(MultilineCommandBoundary, &samples)
        + string_screens(OverlappingCommandBoundary, &samples)
        + string_screens(AsciiWordCommandBoundary, &samples)
}

#[test]
fn keyword_boundaries_preserve_unicode_and_prefix_alternatives() {
    assert_eq!(keyword_boundary_string_screens(), 132_300);
}

regex!(
    DecimalUnit,
    r"^(-?(?:\d+)?\.?\d+) *(milliseconds?|msecs?|ms|seconds?|secs?|s|minutes?|mins?|m|hours?|hrs?|h|days?|d|weeks?|w|years?|yrs?|y)?$",
    dialect = Rust
);
regex!(
    AsciiDecimalUnit,
    r"^(~?(?:[0-9]+)?:?[0-9]+)[ \t]*(ticks?|tks?|t|cycles?|cycs?|c)?$",
    dialect = Rust
);
regex!(
    LazyDecimalUnit,
    r"^(-??\d*?\.??\d+?) *?(seconds??|secs??|s)??$",
    dialect = Rust
);
regex!(
    LetterDecimalUnit,
    r"^(~?[a-c]*:?[a-c]+)[ \t]*(ticks?|t)?$",
    dialect = Rust
);
regex!(
    BoundedDecimalUnit,
    r"^(-?\d{0,4}\.?\d+) *(seconds?|s)?$",
    dialect = Rust
);
regex!(
    MultilineDecimalUnit,
    r"(?m)^(-?\d*\.?\d+) *(seconds?|s)?$",
    dialect = Rust
);

pub(crate) fn decimal_unit_string_screens() -> usize {
    let alphabet = ["1", ".", "-", " ", "s", "a", "\n", "١"];
    let mut samples = Vec::new();
    for length in 0..=4 {
        for mut index in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[index % alphabet.len()]);
                index /= alphabet.len();
            }
            for (prefix, suffix) in [
                ("", ""),
                ("", "seconds"),
                ("1 ", ""),
                ("", "ticks"),
                ("a ", ""),
            ] {
                samples.push(format!("{prefix}{text}{suffix}"));
            }
        }
    }
    for length in [0, 1, 7, 31, 32, 33, 112, 256, 257, 511, 512, 1024, 4096] {
        for text in [
            format!("{}milliseconds", "1".repeat(length + 1)),
            format!("-1.{}seconds", "1".repeat(length + 1)),
            format!("1{}seconds", " ".repeat(length)),
            format!("{}seconds", "١".repeat(length + 1)),
            format!("-1.{}s", "𝟙".repeat(length + 1)),
            format!("{}secondsx", "1".repeat(length + 1)),
            "1".repeat(length + 1),
            format!("{}cycles", "1".repeat(length + 1)),
            format!("~1:{}ticks", "1".repeat(length + 1)),
            format!("1{}ticks", " ".repeat(length)),
            format!("{}ticks", "a".repeat(length + 1)),
            format!("~a:{}t", "b".repeat(length + 1)),
        ] {
            samples.push(text);
        }
    }
    for text in [
        "1",
        ".1",
        "1.",
        "-.1s",
        "-s",
        "1seconds",
        "1second",
        "1sec",
        "1secs",
        "1s",
        "1 seconds",
        "1seconds ",
        "1\n",
        "١s",
        "𝟙s",
        "1..2s",
        "a",
        ":a",
        "~:a",
        "~a:bticks",
        "a:t",
        "a ticks",
    ] {
        samples.push(text.to_owned());
    }
    string_screens(DecimalUnit, &samples)
        + string_screens(AsciiDecimalUnit, &samples)
        + string_screens(LazyDecimalUnit, &samples)
        + string_screens(LetterDecimalUnit, &samples)
        + string_screens(BoundedDecimalUnit, &samples)
        + string_screens(MultilineDecimalUnit, &samples)
}

#[test]
fn decimal_units_preserve_optional_suffixes_and_scalar_minima() {
    assert_eq!(decimal_unit_string_screens(), 141_498);
}

regex!(
    DottedAssignment,
    r"^(\w+)\s*=\s*(\w+(?:\.\w+)+)\s*$",
    dialect = Rust
);
regex!(
    AsciiDottedAssignment,
    r"^([a-z0-9]+)[ \t]*:[ \t]*([a-z0-9]+(?:/[a-z0-9]+)+)[ \t]*$",
    dialect = Rust
);
regex!(
    LazyDottedAssignment,
    r"^(\w+?)\s*?=\s*?(\w+?(?:\.\w+?)+?)\s*?$",
    dialect = Rust
);
regex!(
    BoundedDottedAssignment,
    r"^(\w{1,4})\s*=\s*(\w+(?:\.\w+)+)\s*$",
    dialect = Rust
);
regex!(
    MultilineDottedAssignment,
    r"(?m)^(\w+)\s*=\s*(\w+(?:\.\w+)+)\s*$",
    dialect = Rust
);
regex!(
    UnequalDottedAssignment,
    r"^(\w+)\s*=\s*(\w+(?:\.[a-z]+)+)\s*$",
    dialect = Rust
);

pub(crate) fn dotted_assignment_string_screens() -> usize {
    let alphabet = ["a", "1", "=", ".", " ", "\n", "界", "١"];
    let mut samples = Vec::new();
    for length in 0..=4 {
        for mut index in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[index % alphabet.len()]);
                index /= alphabet.len();
            }
            for (prefix, suffix) in [
                ("", ""),
                ("", "=a.b"),
                ("a=", ""),
                ("a=b.", ""),
                ("", ":a/b"),
                ("a:", ""),
            ] {
                samples.push(format!("{prefix}{text}{suffix}"));
            }
        }
    }
    for length in [0, 1, 7, 31, 32, 33, 112, 256, 257, 511, 512, 1024, 4096] {
        for text in [
            format!("{}=b.c", "a".repeat(length + 1)),
            format!("a={}{}", "b".repeat(length + 1), ".c"),
            format!("a=b{}", ".c".repeat(length + 1)),
            format!("a=b.c{}", " ".repeat(length)),
            format!("a{}={}b.c", " ".repeat(length), " ".repeat(length)),
            format!("{}=١.𝟙", "界".repeat(length + 1)),
            format!("a=b.c{}", "\u{2003}".repeat(length)),
            format!("a={}.!", "b".repeat(length + 1)),
            format!("{}:b/c", "a".repeat(length + 1)),
            format!("a:{}{}", "b".repeat(length + 1), "/c"),
            format!("a:b{}", "/c".repeat(length + 1)),
            format!("a:b/c{}", " ".repeat(length)),
        ] {
            samples.push(text);
        }
    }
    for text in [
        "a=b.c",
        "a=b",
        "a=.b",
        "a=b.",
        "a=b..c",
        "a=b.c.d",
        "a=b.c\n",
        "a=b.c\nx=y.z",
        "界=١.𝟙",
        "a = b . c",
        "a=b.c!",
        "a=b.c\n!",
        "a:b/c",
        "a:b/",
        "a:/b",
        "a:b//c",
    ] {
        samples.push(text.to_owned());
    }
    string_screens(DottedAssignment, &samples)
        + string_screens(AsciiDottedAssignment, &samples)
        + string_screens(LazyDottedAssignment, &samples)
        + string_screens(BoundedDottedAssignment, &samples)
        + string_screens(MultilineDottedAssignment, &samples)
        + string_screens(UnequalDottedAssignment, &samples)
}

#[test]
fn dotted_assignments_preserve_nonempty_segments_and_public_operations() {
    assert_eq!(dotted_assignment_string_screens(), 169_548);
}

regex!(
    ColonSeparatedFields,
    r"^simple(\w+\d+):(.+):(.+):(.+)$",
    dialect = Rust
);
regex!(
    SemicolonSeparatedFields,
    r"^plain([a-z0-9]+[0-9]+);([^\n]+);([^\n]+);([^\n]+)$",
    dialect = Rust
);
regex!(
    LazySeparatedFields,
    r"^simple(\w+?\d+?):(.+?):(.+?):(.+?)$",
    dialect = Rust
);
regex!(
    BoundedSeparatedFields,
    r"^simple(\w{1,4}\d+):(.+):(.+):(.+)$",
    dialect = Rust
);
regex!(
    MultilineSeparatedFields,
    r"(?m)^simple(\w+\d+):(.+):(.+):(.+)$",
    dialect = Rust
);
regex!(
    DisjointSeparatedFields,
    r"^x([a-c]+[d-f]+);([^\n]+);([^\n]+)$",
    dialect = Rust
);
regex!(
    OverlappingSeparatedFields,
    r"^x([a-c]+[b-d]+);([^\n]+);([^\n]+)$",
    dialect = Rust
);

pub(crate) fn separated_fields_string_screens() -> usize {
    let alphabet = ["a", "b", "1", ":", ";", "\n", "界", "١"];
    let mut samples = Vec::new();
    for length in 0..=4 {
        for mut index in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[index % alphabet.len()]);
                index /= alphabet.len();
            }
            for (prefix, suffix) in [
                ("", ""),
                ("simple", ":a:b:c"),
                ("simplea1:", ""),
                ("plain", ";a;b;c"),
                ("plaina1;", ""),
                ("x", ";a;b"),
                ("xad;", ""),
            ] {
                samples.push(format!("{prefix}{text}{suffix}"));
            }
        }
    }
    for length in [0, 1, 7, 31, 32, 33, 112, 256, 257, 1024, 4096] {
        for text in [
            format!("simple{}1:a:b:c", "a".repeat(length + 1)),
            format!("simple{}١:界:b:c", "界".repeat(length + 1)),
            format!("simplea1:{}:b:c", "x".repeat(length + 1)),
            format!("simplea1:a:{}:c", ":".repeat(length + 1)),
            format!("simplea1:a:b:{}", "界".repeat(length + 1)),
            format!("simplea1:{}", "x".repeat(length + 1)),
            format!("simplea1:{}:b:c\n", "x".repeat(length + 1)),
            format!("plain{}1;a;b;c", "a".repeat(length + 1)),
            format!("plaina1;{};b;c", "x".repeat(length + 1)),
            format!("plaina1;a;{};c", ";".repeat(length + 1)),
            format!("x{}d;a;b", "a".repeat(length + 1)),
            format!("x{}d;a;b", "b".repeat(length + 1)),
        ] {
            samples.push(text);
        }
    }
    for text in [
        "simple1:a:b:c",
        "simple11:a:b:c",
        "simple١:a:b:c",
        "simple𝟙𝟚:a:b:c",
        "simplea1:::::",
        "simplea1::::",
        "simplea1:a::b",
        "simplea1:a:b:",
        "simplea1:a:\nb:c",
        "simplea1:a:b:c\nsimplea2:d:e:f",
        "xab;a;b",
        "xad;a;b",
        "xdc;a;b",
        "xcc;a;b",
        "xad;;;;",
        "xad;;;",
    ] {
        samples.push(text.to_owned());
    }
    string_screens(ColonSeparatedFields, &samples)
        + string_screens(SemicolonSeparatedFields, &samples)
        + string_screens(LazySeparatedFields, &samples)
        + string_screens(BoundedSeparatedFields, &samples)
        + string_screens(MultilineSeparatedFields, &samples)
        + string_screens(DisjointSeparatedFields, &samples)
        + string_screens(OverlappingSeparatedFields, &samples)
}

#[test]
fn separated_fields_preserve_header_scalar_minima_and_nonempty_bodies() {
    assert_eq!(separated_fields_string_screens(), 230_405);
}

regex!(
    DecimalFields,
    r"^\s*(\d*\.?\d+)\s*,\s*(\d*\.?\d+)%\s*,\s*(\d*\.?\d+)%\s*(?:,\s*(\d*\.?\d+)\s*)?$",
    dialect = Rust
);
regex!(
    DecimalFieldsAscii,
    r"^[ \t]*([0-9]*:?[0-9]+)[ \t]*;[ \t]*([0-9]*:?[0-9]+)![ \t]*;[ \t]*([0-9]*:?[0-9]+)![ \t]*(?:;[ \t]*([0-9]*:?[0-9]+)[ \t]*)?$",
    dialect = Rust
);
regex!(
    DecimalFieldsLazy,
    r"^\s*?(\d*?\.??\d+?)\s*?,\s*?(\d*?\.??\d+?)%\s*?,\s*?(\d*?\.??\d+?)%\s*?(?:,\s*?(\d*?\.??\d+?)\s*?)??$",
    dialect = Rust
);
regex!(
    DecimalFieldsMultiline,
    r"(?m)^\s*(\d*\.?\d+)\s*,\s*(\d*\.?\d+)%\s*,\s*(\d*\.?\d+)%\s*(?:,\s*(\d*\.?\d+)\s*)?$",
    dialect = Rust
);
regex!(
    DecimalFieldsNfa,
    r"^\s*(\d*\.?\d+)\s*,\s*(\d*\.?\d+)%\s*,\s*(\d*\.?\d+)%\s*(?:,\s*(\d*\.?\d+)\s*)?$",
    dialect = Rust,
    force_backend = Nfa
);

regex!(
    DecimalFieldsPair,
    r"^[ \t]*([0-9]*:?[0-9]+)[ \t]*;[ \t]*([0-9]*:?[0-9]+)![ \t]*$",
    dialect = Rust
);
regex!(
    DecimalFieldsLetters,
    r"^[ \t]*([a-c]*:?[a-c]+)[ \t]*;[ \t]*([a-c]*:?[a-c]+)![ \t]*$",
    dialect = Rust
);
regex!(
    DecimalFieldsBounded,
    r"^[ \t]*([0-9]{0,4}:?[0-9]+)[ \t]*;[ \t]*([0-9]*:?[0-9]+)![ \t]*$",
    dialect = Rust
);

pub(crate) fn decimal_pair_string_screens() -> usize {
    let alphabet = [" ", "1", ":", ";", "!", "a", "\n", "١"];
    let mut samples = Vec::new();
    for length in 0..=4 {
        for mut index in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[index % alphabet.len()]);
                index /= alphabet.len();
            }
            samples.push(text);
        }
    }
    for length in [
        0, 1, 7, 31, 32, 33, 112, 256, 257, 511, 512, 1023, 1024, 4096,
    ] {
        for text in [
            format!("{}1;2!", " ".repeat(length)),
            format!("{};2!", "1".repeat(length + 1)),
            format!("1;{}!", "1".repeat(length + 1)),
            format!("1;2!{}", " ".repeat(length)),
            format!("{}a;b!", " ".repeat(length)),
            format!("{};b!", "a".repeat(length + 1)),
            format!("a;{}!", "b".repeat(length + 1)),
            format!("1:{};2!", "1".repeat(length + 1)),
            format!("a:{};b!", "b".repeat(length + 1)),
            format!("{};2!x", "1".repeat(length + 1)),
        ] {
            samples.push(text);
        }
    }
    for text in [
        "1;2!", ":1;:2!", "1:;2!", "1;;2!", "a;b!", ":a;:b!", "a:;b!", "1;١!", "١;2!", "1;2!\n",
    ] {
        samples.push(text.to_owned());
    }
    string_screens(DecimalFieldsPair, &samples)
        + string_screens(DecimalFieldsLetters, &samples)
        + string_screens(DecimalFieldsBounded, &samples)
}

#[test]
fn decimal_pairs_preserve_disjoint_boundaries_and_scalar_minima() {
    assert_eq!(decimal_pair_string_screens(), 14_493);
}

pub(crate) fn decimal_fields_string_screens() -> usize {
    let alphabet = [" ", "1", ".", ",", "%", "x", "\n", "١"];
    let mut samples = Vec::new();
    for length in 0..=4 {
        for mut index in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[index % alphabet.len()]);
                index /= alphabet.len();
            }

            samples.push(text);
        }
    }
    for length in [0, 1, 7, 112, 256, 257, 511, 512, 1023, 1024] {
        for text in [
            format!("{}1,2%,3%", " ".repeat(length)),
            format!("{}١,٢%,٣%", "\u{2003}".repeat(length)),
            format!("{},2%,3%", "1".repeat(length + 1)),
            format!("1,2%,3%,{}", "1".repeat(length + 1)),
            format!("{},2%,3%x", "1".repeat(length + 1)),
            format!("1,2%,3%,{}x", "1".repeat(length + 1)),
            format!("1,2%,3%{}", " ".repeat(length)),
            format!("1,2%,3%,١{}", "\u{2003}".repeat(length)),
            format!("{}1;2!;3!", " ".repeat(length)),
            format!("1;2!;3!;{}", "1".repeat(length + 1)),
        ] {
            samples.push(text);
        }
    }
    for text in [
        "1,2%,3%",
        ".1,.2%,.3%",
        "1.,2%,3%",
        "1,2%,3%,4",
        "1,2%,3%,",
        "1,2%,3%\n",
        "1,2%,3%,𝟙",
        "1,2%,3%,١x",
    ] {
        samples.push(text.to_owned());
    }
    string_screens(DecimalFields, &samples)
        + string_screens(DecimalFieldsAscii, &samples)
        + string_screens(DecimalFieldsLazy, &samples)
        + string_screens(DecimalFieldsMultiline, &samples)
        + string_screens(DecimalFieldsNfa, &samples)
}

#[test]
fn decimal_fields_preserve_all_public_match_operations() {
    assert_eq!(decimal_fields_string_screens(), 23_945);
}

regex!(
    StackTraceKeywordField,
    r"^\s*(at|in)\s.+(:\d+)",
    dialect = Rust
);
regex!(
    StackTraceKeywordFieldAscii,
    r"^[ \t]*(on|by)[ \t][^\n]+(;[0-9]+)",
    dialect = Rust
);
regex!(
    StackTraceKeywordFieldLazy,
    r"^(\s*?)(at|in)(\s)(.+?)(:\d+?)",
    dialect = Rust
);
regex!(
    StackTraceKeywordFieldBounded,
    r"^\s*(at|in)\s.{1,4}(:\d+)",
    dialect = Rust
);
regex!(
    StackTraceKeywordFieldOverlap,
    r"^[ ai]*(at|in)\s.+(:\d+)",
    dialect = Rust
);
regex!(
    StackTraceKeywordFieldMultiline,
    r"(?m)^\s*(at|in)\s.+(:\d+)",
    dialect = Rust
);
regex!(
    StackTraceKeywordFieldNfa,
    r"^\s*(at|in)\s.+(:\d+)",
    dialect = Rust,
    force_backend = Nfa
);

pub(crate) fn stack_trace_string_screens() -> usize {
    let alphabet = [" ", "a", "t", ":", "1", "x", "\n", "١"];
    let mut samples = Vec::new();
    for length in 0..=4 {
        for mut index in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[index % alphabet.len()]);
                index /= alphabet.len();
            }
            samples.push(text);
        }
    }
    for length in [0, 1, 7, 112, 256, 257, 511, 512, 1023, 1024, 4096] {
        for text in [
            format!("{}at x:1", " ".repeat(length)),
            format!("{}in 界:١", "\u{2003}".repeat(length)),
            format!("at {}:1", "x".repeat(length + 1)),
            format!("at {}:١", "界".repeat(length + 1)),
            format!("at {}:1", ":x".repeat(length + 1)),
            format!("at {}:1\nignored", "x".repeat(length + 1)),
            format!("at {}:x", "x".repeat(length + 1)),
            format!("at {}:1", "\n".repeat(length + 1)),
            format!("on {};1", "x".repeat(length + 1)),
            format!("by {};1", ";x".repeat(length + 1)),
            format!("at {}:𝟙", "x".repeat(length + 1)),
            format!("{}at :1", " ".repeat(length)),
        ] {
            samples.push(text);
        }
    }
    for text in [
        "at :1",
        "at x:1",
        "at :1:2",
        "at x\n:1",
        "at x:1\n",
        "at x:1at y:2",
    ] {
        samples.push(text.to_owned());
    }
    string_screens(StackTraceKeywordField, &samples)
        + string_screens(StackTraceKeywordFieldAscii, &samples)
        + string_screens(StackTraceKeywordFieldLazy, &samples)
        + string_screens(StackTraceKeywordFieldBounded, &samples)
        + string_screens(StackTraceKeywordFieldOverlap, &samples)
        + string_screens(StackTraceKeywordFieldMultiline, &samples)
        + string_screens(StackTraceKeywordFieldNfa, &samples)
}

#[test]
fn stack_trace_fields_preserve_all_public_match_operations() {
    assert_eq!(stack_trace_string_screens(), 33_733);
}

regex!(
    SegmentedVersionSuffix,
    r"[-_]v?\d+(\.\d+)*(-[a-zA-Z0-9]+(\.\d+)?)?$",
    dialect = Rust
);
regex!(
    SegmentedVersionSuffixAscii,
    r"[!~]r?[0-9]+(/[0-9]+)*(#[a-zA-Z0-9]+(/[0-9]+)?)?$",
    dialect = Rust
);
regex!(
    SegmentedVersionSuffixLazy,
    r"([-_])(v??)(\d+?)(\.\d+?)*?(-[a-zA-Z0-9]+?(\.\d+?)??)??$",
    dialect = Rust
);
regex!(
    SegmentedVersionSuffixBounded,
    r"[-_]v?\d+(\.\d+){0,3}(-[a-zA-Z0-9]+(\.\d+)?)?$",
    dialect = Rust
);
regex!(
    SegmentedVersionSuffixMinimum,
    r"[-_]v?\d+(\.\d+)+(-[a-zA-Z0-9]+(\.\d+)?)?$",
    dialect = Rust
);
regex!(
    SegmentedVersionSuffixUnequal,
    r"[-_]v?\d+(\.[1-9]+)*(-[a-zA-Z0-9]+(\.\d+)?)?$",
    dialect = Rust
);
regex!(
    SegmentedVersionSuffixOverlap,
    r"[-_]v?\d+(\.\d+)*(-[a-zA-Z0-9.]+(\.\d+)?)?$",
    dialect = Rust
);
regex!(
    SegmentedVersionSuffixNfa,
    r"[-_]v?\d+(\.\d+)*(-[a-zA-Z0-9]+(\.\d+)?)?$",
    dialect = Rust,
    force_backend = Nfa
);

regex!(OptionalSeparatorPair, r"[+-]\d+:?\d+$", dialect = Rust);
regex!(
    OptionalSeparatorPairAscii,
    r"[!~][0-9]+/?[0-9]+$",
    dialect = Rust
);
regex!(
    OptionalSeparatorPairLazy,
    r"([+-])(\d+?)(:??)(\d+?)$",
    dialect = Rust
);
regex!(
    OptionalSeparatorPairBounded,
    r"[+-]\d{1,4}:?\d+$",
    dialect = Rust
);
regex!(
    OptionalSeparatorPairMinimum,
    r"[+-]\d{2,}:?\d+$",
    dialect = Rust
);
regex!(
    OptionalSeparatorPairUnequal,
    r"[+-][0-9]+:?[1-9]+$",
    dialect = Rust
);
regex!(
    OptionalSeparatorPairOverlap,
    r"[+1]\d+:?\d+$",
    dialect = Rust
);
regex!(
    OptionalSeparatorPairNfa,
    r"[+-]\d+:?\d+$",
    dialect = Rust,
    force_backend = Nfa
);

regex!(
    SourceMapSuffix,
    r#"//[@#]\s*sourceMappingURL=([^\s'"]+)\s*$|/\*[@#]\s*sourceMappingURL=[^\s*'"]+\s*\*/\s*$"#,
    dialect = Rust
);
regex!(
    SourceMapSuffixAscii,
    r"//[@#][ \t]*sourceURL=([^ \t]+)[ \t]*$|/\*[@#][ \t]*sourceURL=[^ \t*]+[ \t]*\*/[ \t]*$",
    dialect = Rust
);
regex!(
    AlternateFieldChains,
    r"(?:![;:]\s*tag=([^\s]+)\s*|@[;:]\s*label=([^\s]+)\s*)$",
    dialect = Rust
);
regex!(
    AlternateFieldChainsLazy,
    r"(?:![;:]\s*?tag=([^\s]+?)\s*?|@[;:]\s*?label=([^\s]+?)\s*?)$",
    dialect = Rust
);

regex!(RepeatedNewlineTail, r"([\n\r][^\S\n\r]*)+$", dialect = Rust);
regex!(
    RepeatedNewlineTailAscii,
    r"([\n\r][ \t]*)+$",
    dialect = Rust
);
regex!(
    RepeatedNewlineTailLazy,
    r"([\n\r][^\S\n\r]*?)+?$",
    dialect = Rust
);
regex!(RepeatedDelimiterTail, r"([;:][ab]*)+$", dialect = Rust);
regex!(
    RepeatedDelimiterTailOverlap,
    r"([;:][ab;]*)+$",
    dialect = Rust
);
regex!(
    RepeatedDelimiterTailBounded,
    r"([;:][ab]{0,4})+$",
    dialect = Rust
);
regex!(
    RepeatedDelimiterTailTwice,
    r"([;:][ab]*){2,}$",
    dialect = Rust
);
regex!(
    RepeatedNewlineTailMultiline,
    r"(?m)([\n\r][ \t]*)+$",
    dialect = Rust
);
regex!(
    RepeatedNewlineTailNfa,
    r"([\n\r][^\S\n\r]*)+$",
    dialect = Rust,
    force_backend = Nfa
);

regex!(NumericKeywordSuffix, r"\s+LIMIT\s+\d+;?$", dialect = Rust);
regex!(
    NumericKeywordSuffixAscii,
    r"[ \t]+(?:LIMIT|TAKE)[ \t]+[0-9]+;?$",
    dialect = Rust
);
regex!(
    NumericKeywordSuffixLazy,
    r"(\s+?)(LIMIT)(\s+?)(\d+?)(;?)$",
    dialect = Rust
);
regex!(
    NumericKeywordSuffixUnicode,
    r"\s+(?:工具|界)\s+\d+!?$",
    dialect = Rust
);
regex!(
    NumericKeywordSuffixOverlap,
    r"a+(?:a|ab)b+[0-9]+;?$",
    dialect = Rust
);
regex!(
    NumericKeywordSuffixOverlappingRuns,
    r"\s+LIMIT[ 0-9]+[0-9]+;?$",
    dialect = Rust
);
regex!(
    NumericKeywordSuffixDigitMarker,
    r"\s+LIMIT\s+[0-9]+1?$",
    dialect = Rust
);
regex!(
    NumericKeywordSuffixMultiline,
    r"(?m)\s+LIMIT\s+\d+;?$",
    dialect = Rust
);
regex!(
    NumericKeywordSuffixFolded,
    r"(?i)\s+LIMIT\s+\d+;?$",
    dialect = Rust
);
regex!(
    NumericKeywordSuffixNfa,
    r"\s+LIMIT\s+\d+;?$",
    dialect = Rust,
    force_backend = Nfa
);

regex!(
    AnchoredCollection,
    r"^(?:non-empty-)?(?:list|array)<[^>]*?([\w\\]+)>$",
    dialect = Rust
);
regex!(
    AnchoredCollectionAscii,
    r"^(?:non-empty-)?(?:list|array)<[^>]*?([A-Za-z0-9_\\]+)>$",
    dialect = Rust
);
regex!(
    AnchoredCollectionGreedy,
    r"^(?:non-empty-)?(?:list|array)<[^>]*([\w\\]+)>$",
    dialect = Rust
);
regex!(
    AnchoredCollectionOverlap,
    r"^(a|ab)[^>]*?([ab]+)>$",
    dialect = Rust
);
regex!(
    AnchoredCollectionUnicodePrefix,
    r"^工具<[^>]*?([\w\\]+)>$",
    dialect = Rust
);
regex!(
    AnchoredCollectionOtherDelimiter,
    r"^(?:box|bag):[^!]*?([ab]+)!$",
    dialect = Rust
);
regex!(
    AnchoredCollectionBounded,
    r"^list<[^>]{0,4}?([\w\\]+)>$",
    dialect = Rust
);
regex!(
    AnchoredCollectionTerminalContainsDelimiter,
    r"^list<[^>]*?([ab>]+)>$",
    dialect = Rust
);
regex!(
    AnchoredCollectionMultiline,
    r"(?m)^list<[^>]*?([\w\\]+)>$",
    dialect = Rust
);
regex!(
    AnchoredCollectionNfa,
    r"^(?:non-empty-)?(?:list|array)<[^>]*?([\w\\]+)>$",
    dialect = Rust,
    force_backend = Nfa
);

regex!(
    AnchoredAutomaticRecord,
    r#"(?s)^automatic (aggressive )?(vacuum|analyze) of table "([^"]+)"(.*)$"#,
    dialect = Rust
);
regex!(
    AnchoredDelimitedRecord,
    r#"(?s)^begin (?:x|y) "([^"]+)"(.*)$"#,
    dialect = Rust
);
regex!(
    AnchoredDelimitedOverlap,
    r#"(?s)^(a|ab)([^"]+)".*$"#,
    dialect = Rust
);
regex!(
    AnchoredDelimitedUnicode,
    r#"(?s)^工具 "([^"]+)".*$"#,
    dialect = Rust
);
regex!(
    AnchoredDelimitedLazy,
    r#"(?s)^begin (?:x|y) "([^"]+?)".*?$"#,
    dialect = Rust
);
regex!(
    AnchoredDelimitedNullable,
    r#"(?s)^begin (?:x|y) "([^"]*)".*$"#,
    dialect = Rust
);
regex!(
    AnchoredDelimitedBounded,
    r#"(?s)^begin (?:x|y) "([^"]{1,4})".*$"#,
    dialect = Rust
);
regex!(
    AnchoredDelimitedRestrictedTail,
    r#"^begin (?:x|y) "([^"]+)".*$"#,
    dialect = Rust
);
regex!(
    AnchoredDelimitedHighDelimiter,
    r"(?s)^begin ([^界]+)界.*$",
    dialect = Rust
);
regex!(
    AnchoredDelimitedFolded,
    r#"(?is)^begin (?:x|y) "([^"]+)".*$"#,
    dialect = Rust
);
regex!(
    AnchoredDelimitedNfa,
    r#"(?s)^begin (?:x|y) "([^"]+)"(.*)$"#,
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    AnchoredDelimitedSinglePrefix,
    r#"(?s)^begin x "([^"]+)".*$"#,
    dialect = Rust
);
regex!(
    AnchoredDelimitedBytes,
    r#"(?s-u:^begin (?:x|y) "([^"]+)".*$)"#,
    dialect = Rust,
    bytes
);

regex!(
    AnchoredKeyword,
    r"^\s*(create|alter|truncate|drop)\s",
    dialect = Rust
);
regex!(
    AnchoredKeywordAscii,
    r"(?-u:^\s*(create|alter|truncate|drop)\s)",
    dialect = Rust
);
regex!(AnchoredKeywordOverlap, r"^[ ]*(a|ab)c", dialect = Rust);
regex!(AnchoredKeywordLazy, r"^[ ]*?(a|ab)c", dialect = Rust);
regex!(AnchoredKeywordUnicode, r"^[é ]*(工具|界)\s", dialect = Rust);
regex!(
    AnchoredKeywordFinite,
    r"^[ ]*(a[bc]{1,2}|xy)c",
    dialect = Rust
);
regex!(
    AnchoredKeywordNfa,
    r"^\s*(create|alter|truncate|drop)\s",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    AnchoredKeywordFolded,
    r"(?i:^\s*(create|alter|truncate|drop)\s)",
    dialect = Rust
);
regex!(AnchoredKeywordSharedFirst, r"^[ a]*(a|ab)c", dialect = Rust);
regex!(
    AnchoredKeywordBytes,
    r"(?-u:^\s*(create|alter|truncate|drop)\s)",
    dialect = Rust,
    bytes
);
regex!(AnchoredKeywordDistinct, r"^[ ]*(ab|xy)[bc]", dialect = Rust);
regex!(
    AnchoredKeywordDistinctLazy,
    r"^[ ]*?(ab|xy)[bc]",
    dialect = Rust
);
regex!(
    AnchoredKeywordDistinctFinite,
    r"^[ ]*(a[bc]{1,2}|xy)[bc]",
    dialect = Rust
);

regex!(
    EntryPoint,
    r"\s*(?P<name>.+?)\s*=\s*(?P<module>[\w.]+)\s*(:\s*(?P<attr>[\w.]+))?\s*(?P<extras>\[.*\])?\s*$",
    dialect = Rust
);
regex!(
    EntryPointReverse,
    r"\s*(?P<name>.+?)\s*=\s*(?P<module>[\w.]+)\s*(:\s*(?P<attr>[\w.]+))?\s*(?P<extras>\[.*\])?\s*$",
    dialect = Rust,
    force_backend = Reverse
);
regex!(
    Sass,
    r"([\.*\}]|\{([^\}]*,)?)s([ac]|\[[ac]{2}\]|\{[ac,]{3}\})ss(,[^\}]*\}|\})?$",
    dialect = Rust
);
regex!(
    SassNfa,
    r"([\.*\}]|\{([^\}]*,)?)s([ac]|\[[ac]{2}\]|\{[ac,]{3}\})ss(,[^\}]*\}|\})?$",
    dialect = Rust,
    force_backend = Nfa
);
regex!(OptionalField, r"(a|aa)*=(?:[a-z]+)?[ ]*$", dialect = Rust);
regex!(NullableField, r"(a|aa)*=?[ ]*$", dialect = Rust);
regex!(Boundary, r"(a|aa)*=[a-z]+\b$", dialect = Rust);
regex!(Multiline, r"(?m:(a|aa)*=[a-z]+$)", dialect = Rust);
regex!(AnchoredStart, r"^(a|aa)*=[a-z]+$", dialect = Rust);
regex!(ClassOps, r"(a|aa)*=[a-z&&[^x]]+$", dialect = Rust);
regex!(
    EntryPointBytes,
    r"(?-u:\s*(?P<name>.+?)\s*=\s*(?P<module>[\w.]+)\s*(:\s*(?P<attr>[\w.]+))?\s*(?P<extras>\[.*\])?\s*$)",
    dialect = Rust,
    bytes
);
regex!(
    SassBytes,
    r"(?-u:([\.*\}]|\{([^\}]*,)?)s([ac]|\[[ac]{2}\]|\{[ac,]{3}\})ss(,[^\}]*\}|\})?$)",
    dialect = Rust,
    bytes
);
regex!(
    NullableBytes,
    r"(?-u:(a|aa)*=?[ ]*$)",
    dialect = Rust,
    bytes
);
regex!(
    FormatSelector,
    r"(?P<bw>best|worst|b|w)(?P<type>video|audio|v|a)?(?P<mod>\*)?(?:\.(?P<n>[1-9]\d*))?$",
    dialect = Rust
);
regex!(
    FormatSelectorNfa,
    r"(?P<bw>best|worst|b|w)(?P<type>video|audio|v|a)?(?P<mod>\*)?(?:\.(?P<n>[1-9]\d*))?$",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    FormatSelectorReverse,
    r"(?P<bw>best|worst|b|w)(?P<type>video|audio|v|a)?(?P<mod>\*)?(?:\.(?P<n>[1-9]\d*))?$",
    dialect = Rust,
    force_backend = Reverse
);
regex!(
    FormatSelectorAscii,
    r"(best|worst|b|w)(video|audio|v|a)?(\*)?(?:\.([1-9][0-9]*))?$",
    dialect = Rust
);
regex!(
    FormatSelectorPython,
    r"(?P<bw>best|worst|b|w)(?P<type>video|audio|v|a)?(?P<mod>\*)?(?:\.(?P<n>[1-9]\d*))?$",
    dialect = Python
);
regex!(
    FormatSelectorBytes,
    r"(?-u:(?P<bw>best|worst|b|w)(?P<type>video|audio|v|a)?(?P<mod>\*)?(?:\.(?P<n>[1-9]\d*))?$)",
    dialect = Rust,
    bytes
);
regex!(
    FormatSelectorBytesNfa,
    r"(?-u:(?P<bw>best|worst|b|w)(?P<type>video|audio|v|a)?(?P<mod>\*)?(?:\.(?P<n>[1-9]\d*))?$)",
    dialect = Rust,
    bytes,
    force_backend = Nfa
);
regex!(Dimensions, r"(([0-9]+)x([0-9]+)[^0-9]*)$", dialect = Rust);
regex!(
    DimensionsReverse,
    r"(([0-9]+)x([0-9]+)[^0-9]*)$",
    dialect = Rust,
    force_backend = Reverse
);
regex!(VersionSuffix, r"(\+.*|[.-]dev\..*)$", dialect = Rust);
regex!(
    VersionSuffixReverse,
    r"(\+.*|[.-]dev\..*)$",
    dialect = Rust,
    force_backend = Reverse
);
regex!(
    DimensionsBytes,
    r"(?-u:(([0-9]+)x([0-9]+)[^0-9]*)$)",
    dialect = Rust,
    bytes
);
regex!(
    DimensionsBytesReverse,
    r"(?-u:(([0-9]+)x([0-9]+)[^0-9]*)$)",
    dialect = Rust,
    bytes,
    force_backend = Reverse
);
regex!(
    VersionSuffixBytes,
    r"(?-u:(\+.*|[.-]dev\..*)$)",
    dialect = Rust,
    bytes
);
regex!(
    VersionSuffixBytesReverse,
    r"(?-u:(\+.*|[.-]dev\..*)$)",
    dialect = Rust,
    bytes,
    force_backend = Reverse
);
regex!(
    ArrayType,
    r"^(?:non-empty-)?(?:list|array)<[^>]*?([\w\\]+)>$",
    dialect = Rust
);
regex!(
    ArrayTypeNfa,
    r"^(?:non-empty-)?(?:list|array)<[^>]*?([\w\\]+)>$",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    ArrayTypeBytes,
    r"(?-u:^(?:non-empty-)?(?:list|array)<[^>]*?([\w\\]+)>$)",
    dialect = Rust,
    bytes
);
regex!(
    ArrayTypeBytesNfa,
    r"(?-u:^(?:non-empty-)?(?:list|array)<[^>]*?([\w\\]+)>$)",
    dialect = Rust,
    bytes,
    force_backend = Nfa
);
regex!(
    Vacuum,
    r#"(?s)^automatic (aggressive )?(vacuum|analyze) of table "([^"]+)"(.*)$"#,
    dialect = Rust
);
regex!(
    VacuumNfa,
    r#"(?s)^automatic (aggressive )?(vacuum|analyze) of table "([^"]+)"(.*)$"#,
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    VacuumFolded,
    r#"(?si)^automatic (aggressive )?(vacuum|analyze) of table "([^"]+)"(.*)$"#,
    dialect = Rust
);
regex!(
    VacuumBytes,
    r#"(?s-u:^automatic (aggressive )?(vacuum|analyze) of table "([^"]+)"(.*)$)"#,
    dialect = Rust,
    bytes
);
regex!(
    VacuumBytesNfa,
    r#"(?s-u:^automatic (aggressive )?(vacuum|analyze) of table "([^"]+)"(.*)$)"#,
    dialect = Rust,
    bytes,
    force_backend = Nfa
);
regex!(Latin1Prefix, r"^\x89\xaa(a|aa)+$", dialect = Rust);
regex!(
    Latin1PrefixNfa,
    r"^\x89\xaa(a|aa)+$",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    Latin1PrefixBytes,
    r"(?-u:^\x89\xaa(a|aa)+$)",
    dialect = Rust,
    bytes
);
regex!(
    Latin1PrefixBytesNfa,
    r"(?-u:^\x89\xaa(a|aa)+$)",
    dialect = Rust,
    bytes,
    force_backend = Nfa
);
regex!(
    Latin1Utf8PairBytes,
    r"(?-u:^\xc3\xa9(a|aa)+$)",
    dialect = Rust,
    bytes
);
regex!(
    Latin1PrefixCpsBytes,
    r"(?-u:^\x89\xaa([ab]+)$)",
    dialect = Rust,
    bytes,
    force_backend = Cps
);
regex!(OptionalOverlap, r"^a?ab([0-9]+)$", dialect = Rust);
regex!(OptionalOverlapLazy, r"^a??ab([0-9]+)$", dialect = Rust);
regex!(
    OptionalOverlapNfa,
    r"^a?ab([0-9]+)$",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    OptionalUnicode,
    r"^(?:é)?(?:ab|ac)([0-9]+)$",
    dialect = Rust
);
regex!(
    OptionalFolded,
    r"(?i:^(?:xy)?(?:ab|ac)([0-9]+)$)",
    dialect = Rust
);
regex!(
    ArrayTypeFolded,
    r"(?i:^(?:non-empty-)?(?:list|array)<[^>]*?([\w\\]+)>$)",
    dialect = Rust
);
regex!(
    OptionalOverlapBytes,
    r"(?-u:^a?ab([0-9]+)$)",
    dialect = Rust,
    bytes
);
regex!(
    OptionalOverlapLazyBytes,
    r"(?-u:^a??ab([0-9]+)$)",
    dialect = Rust,
    bytes
);
regex!(
    OptionalLatin1Bytes,
    r"(?-u:^(?:\x89\xaa)?(?:ab|ac)([0-9]+)$)",
    dialect = Rust,
    bytes
);

fn samples() -> Vec<String> {
    let alphabet = [" ", "a", "=", ".", "}", ",", "s", "é", "\n"];
    let mut samples = Vec::new();
    for length in 0..=3 {
        for mut ordinal in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[ordinal % alphabet.len()]);
                ordinal /= alphabet.len();
            }
            samples.push(text);
        }
    }
    for length in [0, 7, 112, 256, 257] {
        for suffix in [
            "tool=package.module",
            "tool = package.module:run [extra] ",
            "工具 = café.模块:函数 [é🦀] \u{2003}",
            "工具 = 𝒜.𝟙:函数 [extra]",
            "tool = package : ",
            "tool = package [",
            "tool = : ",
            "tool = package\n",
            "tool = package\r\n",
            "tool = package\u{2028}",
            "tool = package!",
            "tool = package🦀",
            ".sass",
            "*scss",
            "}s[ac]ss",
            "{prefix,s{a,c}ss,tail}",
            "{é🦀,s[ac]ss,é🦀}",
            "{s,s,s,s}",
            ".sass\n",
            ".sass🦀",
            "aaaa=word",
            "aaaa=word ",
            "aaaa=x",
            "aaaa=",
            "aaaa=word\naaaa=word",
            "aaaa=word\n",
            "aaaa=word\r\n",
        ] {
            samples.push(format!("{}{}", "~".repeat(length), suffix));
        }
    }
    samples
}

fn string_screens<R: Regex>(matcher: R, samples: &[String]) -> usize {
    string_screens_reference(matcher, samples, false)
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn string_screens_reference<R: Regex>(
    matcher: R,
    samples: &[String],
    allow_final_newline: bool,
) -> usize {
    let pattern = matcher.as_str();
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for text in samples {
        let reference_text = if allow_final_newline {
            text.strip_suffix('\n').unwrap_or(text)
        } else {
            text
        };
        let expected: Vec<_> = reference
            .find_iter(reference_text)
            .map(|m| (m.start(), m.end()))
            .collect();
        assert_eq!(
            matcher.count(text),
            expected.len(),
            "Count {pattern} {text:?}"
        );
        assert_eq!(
            matcher.is_match(text),
            reference.is_match(reference_text),
            "{pattern} {text:?}"
        );
        let actual: Vec<_> = matcher
            .find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect();
        assert_eq!(actual, expected, "Find {pattern} {text:?}");
        let expected: Vec<Vec<_>> = reference
            .captures_iter(reference_text)
            .map(|caps| {
                (0..reference.captures_len())
                    .map(|group| caps.get(group).map(|m| (m.start(), m.end())))
                    .collect()
            })
            .collect();
        let actual: Vec<Vec<_>> = matcher
            .captures_iter(text)
            .map(|caps| {
                (0..reference.captures_len())
                    .map(|group| caps.get(group).map(|m| (m.start(), m.end())))
                    .collect()
            })
            .collect();
        assert_eq!(actual, expected, "Captures {pattern} {text:?}");
    }
    samples.len()
}

pub(crate) fn bounded_string_screens() -> usize {
    let samples = samples();
    string_screens(EntryPoint, &samples)
        + string_screens(EntryPointReverse, &samples)
        + string_screens(Sass, &samples)
        + string_screens(SassNfa, &samples)
        + string_screens(OptionalField, &samples)
        + string_screens(NullableField, &samples)
        + string_screens(Boundary, &samples)
        + string_screens(Multiline, &samples)
        + string_screens(AnchoredStart, &samples)
        + string_screens(ClassOps, &samples)
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn byte_screens<R: Regex<[u8]>>(matcher: R, samples: &[Vec<u8>]) -> usize {
    let pattern = matcher.as_str();
    let reference = regex::bytes::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for text in samples {
        let expected: Vec<_> = reference
            .find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect();
        assert_eq!(
            matcher.count(text),
            expected.len(),
            "Count {pattern} {text:?}"
        );
        assert_eq!(
            matcher.is_match(text),
            reference.is_match(text),
            "{pattern} {text:?}"
        );
        let actual: Vec<_> = matcher
            .find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect();
        assert_eq!(actual, expected, "Find {pattern} {text:?}");
        let expected: Vec<Vec<_>> = reference
            .captures_iter(text)
            .map(|caps| {
                (0..reference.captures_len())
                    .map(|group| caps.get(group).map(|m| (m.start(), m.end())))
                    .collect()
            })
            .collect();
        let actual: Vec<Vec<_>> = matcher
            .captures_iter(text)
            .map(|caps| {
                (0..reference.captures_len())
                    .map(|group| caps.get(group).map(|m| (m.start(), m.end())))
                    .collect()
            })
            .collect();
        assert_eq!(actual, expected, "Captures {pattern} {text:?}");
    }
    samples.len()
}

fn eager_reverse_samples() -> Vec<String> {
    let alphabet = ["1", "x", "+", "-", ".", "d", "é", "\n"];
    let mut samples = Vec::new();
    for length in 0..=4 {
        for mut ordinal in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[ordinal % alphabet.len()]);
                ordinal /= alphabet.len();
            }
            samples.push(text);
        }
    }
    for length in [0, 1, 7, 112, 256, 257, 1024, 4096] {
        for prefix in ["1", "1x2_", "+", "-dev.", "é"] {
            for suffix in [
                "1x2",
                "1x2!",
                "1x2\n",
                "+",
                "-dev.",
                ".dev.tail",
                "+\n",
                "!",
            ] {
                samples.push(format!("{}{suffix}", prefix.repeat(length)));
            }
        }
        samples.push(format!("1x2{}", "_".repeat(length)));
        samples.push(format!("+{}", "_".repeat(length)));
    }
    samples
}

pub(crate) fn eager_reverse_string_screens() -> usize {
    let samples = eager_reverse_samples();
    string_screens(Dimensions, &samples)
        + string_screens(DimensionsReverse, &samples)
        + string_screens(VersionSuffix, &samples)
        + string_screens(VersionSuffixReverse, &samples)
}

pub(crate) fn eager_reverse_byte_screens() -> usize {
    let mut samples: Vec<_> = eager_reverse_samples()
        .into_iter()
        .map(String::into_bytes)
        .collect();
    for suffix in [b"1x2".as_slice(), b"+", b"-dev.", b"1x2\n"] {
        for invalid in [b"\xff".as_slice(), b"\xc0\xaf", b"\xf0\x9f", b"\x80"] {
            samples.push([invalid, suffix].concat());
            samples.push([suffix, invalid].concat());
        }
    }
    byte_screens(DimensionsBytes, &samples)
        + byte_screens(DimensionsBytesReverse, &samples)
        + byte_screens(VersionSuffixBytes, &samples)
        + byte_screens(VersionSuffixBytesReverse, &samples)
}

fn anchored_array_samples() -> Vec<String> {
    let alphabet = ["a", "l", "<", ">", "\\", "é", "\n"];
    let mut samples = Vec::new();
    for length in 0..=3 {
        for mut ordinal in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[ordinal % alphabet.len()]);
                ordinal /= alphabet.len();
            }
            samples.push(text);
        }
    }
    for prefix in [
        "array",
        "list",
        "non-empty-array",
        "non-empty-list",
        "arrayX",
        "Xarray",
    ] {
        for body in [
            "", "int", "\\Type", "工具", "a int", "a>b", " ", "\n", "a\\b",
        ] {
            for ending in ["", ">", ">!", ">\n"] {
                samples.push(format!("{prefix}<{body}{ending}"));
            }
        }
    }
    for length in [0, 7, 112, 256, 257, 1024, 2048, 4096] {
        samples.push("a".repeat(length));
        samples.push(format!("{}array<int>", "a".repeat(length)));
        samples.push(format!("array<{}int>", "a".repeat(length)));
        samples.push(format!("non-empty-list<{}工具>", "é".repeat(length)));
        samples.push(format!("array<{}int>!", "a".repeat(length)));
        samples.push(format!("array<{} int>", "a".repeat(length)));
    }
    samples
}

pub(crate) fn anchored_array_string_screens() -> usize {
    let samples = anchored_array_samples();
    string_screens(ArrayType, &samples) + string_screens(ArrayTypeNfa, &samples)
}

pub(crate) fn anchored_array_byte_screens() -> usize {
    let mut samples: Vec<_> = anchored_array_samples()
        .into_iter()
        .map(String::into_bytes)
        .collect();
    for invalid in [b"\xff".as_slice(), b"\xc0\xaf", b"\xf0\x9f", b"\x80"] {
        samples.push([b"array<".as_slice(), invalid, b"int>"].concat());
        samples.push([invalid, b"array<int>"].concat());
    }
    byte_screens(ArrayTypeBytes, &samples) + byte_screens(ArrayTypeBytesNfa, &samples)
}

fn anchored_literal_samples() -> Vec<String> {
    let mut samples = vec![
        String::new(),
        "automatic".into(),
        "Automatic ".into(),
        "自动".into(),
    ];
    for head in [
        "automatic ",
        "AUTOMATIC ",
        "automatiX ",
        "Xautomatic ",
        "automatic\n",
    ] {
        for aggressive in ["", "aggressive ", "AGGRESSIVE "] {
            for operation in ["vacuum", "analyze", "VACUUM", "invalid"] {
                for table in ["t", "工具", "", "a\"b"] {
                    for tail in ["", "\nbody", "!", "\u{2003}"] {
                        samples.push(format!(
                            "{head}{aggressive}{operation} of table \"{table}\"{tail}"
                        ));
                    }
                }
            }
        }
    }
    for length in [0, 7, 112, 256, 257, 1024, 4096] {
        samples.push("a".repeat(length));
        samples.push("!".repeat(length));
        samples.push(format!("{}vacuum", "a".repeat(length)));
        samples.push(format!(
            "automatic vacuum of table \"t\"{}",
            "a".repeat(length)
        ));
        samples.push(format!(
            "automatic aggressive analyze of table \"工具\"{}",
            "é".repeat(length)
        ));
        samples.push(format!(
            "automatic vacuum of table \"{}",
            "a".repeat(length)
        ));
        samples.push(format!(
            "automatiX vacuum of table \"t\"{}",
            "a".repeat(length)
        ));
    }
    samples
}

pub(crate) fn anchored_literal_string_screens() -> usize {
    let samples = anchored_literal_samples();
    string_screens(Vacuum, &samples)
        + string_screens(VacuumNfa, &samples)
        + string_screens(VacuumFolded, &samples)
}

pub(crate) fn anchored_literal_byte_screens() -> usize {
    let mut samples: Vec<_> = anchored_literal_samples()
        .into_iter()
        .map(String::into_bytes)
        .collect();
    for invalid in [b"\xff".as_slice(), b"\xc0\xaf", b"\xf0\x9f", b"\x80"] {
        samples.push([b"automatic vacuum of table \"".as_slice(), invalid, b"\""].concat());
        samples.push([invalid, b"automatic vacuum of table \"t\""].concat());
    }
    byte_screens(VacuumBytes, &samples) + byte_screens(VacuumBytesNfa, &samples)
}

#[test]
fn anchored_literal_preflight_preserves_public_string_operations() {
    assert_eq!(anchored_literal_string_screens(), 3039);
}

#[test]
fn anchored_literal_preflight_preserves_public_byte_operations() {
    assert_eq!(anchored_literal_byte_screens(), 2042);
}

pub(crate) fn latin1_prefix_string_screens() -> usize {
    assert_eq!(Latin1Prefix.count("\u{89}\u{aa}a"), 1);
    let alphabet = ["a", "b", "\u{89}", "\u{aa}", "\u{c2}", "\n"];
    let mut samples = Vec::new();
    for length in 0..=3 {
        for mut ordinal in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[ordinal % alphabet.len()]);
                ordinal /= alphabet.len();
            }
            samples.push(text);
        }
    }
    for length in [0, 1, 2, 7, 112, 256, 257, 1024, 4096] {
        let payload = "a".repeat(length);
        for text in [
            format!("\u{89}\u{aa}{payload}"),
            format!("\u{89}\u{ab}{payload}"),
            format!("\u{c2}\u{89}\u{c2}\u{aa}{payload}"),
            format!("x\u{89}\u{aa}{payload}"),
            format!("\u{89}\u{aa}{payload}!"),
            format!("\u{89}\u{aa}{payload}\n"),
            format!("\u{89}\u{aa}{payload}\u{ff}"),
        ] {
            samples.push(text);
        }
    }
    string_screens(Latin1Prefix, &samples) + string_screens(Latin1PrefixNfa, &samples)
}

pub(crate) fn latin1_prefix_byte_screens() -> usize {
    assert!(Latin1PrefixBytes.is_match(b"\x89\xaaa"));
    assert_eq!(Latin1PrefixBytes.count(b"\x89\xaaa"), 1);
    assert_eq!(Latin1Utf8PairBytes.count(b"\xc3\xa9a"), 1);
    assert!(Latin1PrefixCpsBytes.is_match(b"\x89\xaaa"));
    assert_eq!(Latin1PrefixCpsBytes.count(b"\x89\xaaa"), 1);
    let alphabet = [0, b'a', b'b', 0x89, 0xaa, 0xc2, 0xff];
    let mut samples = Vec::new();
    for length in 0..=3 {
        for mut ordinal in 0..alphabet.len().pow(length) {
            let mut bytes = Vec::new();
            for _ in 0..length {
                bytes.push(alphabet[ordinal % alphabet.len()]);
                ordinal /= alphabet.len();
            }
            samples.push(bytes);
        }
    }
    for byte in 0..=255 {
        samples.push(vec![byte, 0xaa, b'a']);
        samples.push(vec![0x89, byte, b'a']);
    }
    for length in [0, 1, 2, 7, 112, 256, 257, 1024, 4096] {
        let payload = vec![b'a'; length];
        for (prefix, ending) in [
            (b"\x89\xaa".as_slice(), b"".as_slice()),
            (b"\x89x", b""),
            (b"\xc2\x89\xc2\xaa", b""),
            (b"x\x89\xaa", b""),
            (b"\x89\xaa", b"!"),
            (b"\x89\xaa", b"\n"),
            (b"\x89\xaa", b"\xff"),
        ] {
            samples.push([prefix, &payload, ending].concat());
        }
    }
    let utf8_pair_samples = [
        b"\xc3\xa9a".to_vec(),
        b"\xc3\xa9aa".to_vec(),
        b"\xc3\xa9ab".to_vec(),
        b"\xc3\xa9a!".to_vec(),
        b"\xc3\x83\xc2\xa9a".to_vec(),
        b"\xc3\xa9".to_vec(),
        b"x\xc3\xa9a".to_vec(),
        b"\xc3".to_vec(),
        Vec::new(),
    ];
    byte_screens(Latin1PrefixBytes, &samples)
        + byte_screens(Latin1PrefixBytesNfa, &samples)
        + byte_screens(Latin1PrefixCpsBytes, &samples)
        + byte_screens(Latin1Utf8PairBytes, &utf8_pair_samples)
}

#[test]
fn anchored_prefix_preflight_preserves_utf8_text_literals() {
    assert_eq!(latin1_prefix_string_screens(), 644);
}

#[test]
fn anchored_prefix_preflight_reads_and_encodes_latin1_bytes() {
    assert_eq!(latin1_prefix_byte_screens(), 2934);
}

fn optional_prefix_samples() -> Vec<String> {
    let alphabet = ["a", "b", "c", "1", "x", "y", "é", "\n"];
    let mut samples = Vec::new();
    for length in 0..=3 {
        for mut ordinal in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[ordinal % alphabet.len()]);
                ordinal /= alphabet.len();
            }
            samples.push(text);
        }
    }
    for prefix in [
        "", "a", "aa", "ab", "ac", "aab", "aac", "xyab", "xyac", "éab", "éac", "XyAB", "AB",
        "XYAC", "xayb",
    ] {
        for payload in ["", "1", "12", "0", "b", "!"] {
            for ending in ["", "\n", "!"] {
                samples.push(format!("{prefix}{payload}{ending}"));
            }
        }
    }
    samples
}

pub(crate) fn optional_prefix_string_screens() -> usize {
    for text in ["ab1", "aab1"] {
        assert_eq!(OptionalOverlap.count(text), 1);
        assert_eq!(OptionalOverlapLazy.count(text), 1);
    }
    assert_eq!(OptionalUnicode.count("éab1"), 1);
    assert_eq!(OptionalFolded.count("XYAB1"), 1);
    assert_eq!(ArrayTypeFolded.count("NON-EMPTY-LIST<int>"), 1);
    let samples = optional_prefix_samples();
    let arrays = anchored_array_samples();
    let arrays: Vec<_> = arrays
        .iter()
        .cloned()
        .chain(arrays.iter().map(|text| text.to_uppercase()))
        .collect();
    string_screens(OptionalOverlap, &samples)
        + string_screens(OptionalOverlapLazy, &samples)
        + string_screens(OptionalOverlapNfa, &samples)
        + string_screens(OptionalUnicode, &samples)
        + string_screens(OptionalFolded, &samples)
        + string_screens(ArrayTypeFolded, &arrays)
}

pub(crate) fn optional_prefix_byte_screens() -> usize {
    assert_eq!(OptionalLatin1Bytes.count(b"\x89\xaaab1"), 1);
    assert_eq!(OptionalLatin1Bytes.count(b"ab1"), 1);
    let mut samples: Vec<_> = optional_prefix_samples()
        .into_iter()
        .map(String::into_bytes)
        .collect();
    for bytes in [
        b"\x89\xaaab1".as_slice(),
        b"\x89\xaaac12",
        b"\x89\xaaab",
        b"\x89xab1",
        b"\xc2\x89\xc2\xaaab1",
        b"\xffab1",
        b"ab1\xff",
        b"\x89\xaaab1!",
    ] {
        samples.push(bytes.to_vec());
    }
    byte_screens(OptionalOverlapBytes, &samples)
        + byte_screens(OptionalOverlapLazyBytes, &samples)
        + byte_screens(OptionalLatin1Bytes, &samples)
}

#[test]
fn optional_literal_prefixes_preserve_public_operations() {
    assert_eq!(optional_prefix_string_screens(), 5603);
    assert_eq!(optional_prefix_byte_screens(), 2589);
}

#[test]
fn anchored_count_keeps_spans_and_captures_across_the_primary_band() {
    assert_eq!(anchored_array_string_screens(), 1328);
}

#[test]
fn anchored_count_keeps_byte_operations_across_the_primary_band() {
    assert_eq!(anchored_array_byte_screens(), 1344);
}

#[test]
fn eager_reverse_count_preserves_public_string_operations() {
    assert_eq!(eager_reverse_string_screens(), 20068);
}

#[test]
fn eager_reverse_count_preserves_public_byte_operations() {
    assert_eq!(eager_reverse_byte_screens(), 20196);
}

pub(crate) fn bounded_byte_screens() -> usize {
    let mut samples: Vec<_> = samples().into_iter().map(String::into_bytes).collect();
    for suffix in [b"name=module".as_slice(), b".sass", b"aaaa=word"] {
        for prefix in [b"\xff".as_slice(), b"\xc0\xaf", b"\xf0\x9f"] {
            samples.push([prefix, suffix].concat());
            samples.push([suffix, prefix].concat());
        }
    }
    byte_screens(EntryPointBytes, &samples)
        + byte_screens(SassBytes, &samples)
        + byte_screens(NullableBytes, &samples)
}

#[test]
fn end_anchored_reverse_count_preserves_public_string_operations() {
    assert_eq!(bounded_string_screens(), 9550);
}

#[test]
fn end_anchored_reverse_count_preserves_public_byte_operations() {
    assert_eq!(bounded_byte_screens(), 2919);
}

fn format_selector_samples() -> Vec<String> {
    let alphabet = ["b", "w", ".", "1", "٢", "*", "\n"];
    let mut samples = Vec::new();
    for length in 0..=3 {
        for mut ordinal in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[ordinal % alphabet.len()]);
                ordinal /= alphabet.len();
            }
            samples.push(text);
        }
    }
    for bw in ["best", "worst", "b", "w"] {
        for kind in ["", "video", "audio", "v", "a"] {
            for modifier in ["", "*"] {
                for number in ["", ".1", ".12", ".1٢", ".0", ".", "..1"] {
                    for prefix in ["", "junk ", "bw", "é"] {
                        for ending in ["", "\n", "!", "🦀"] {
                            samples.push(format!("{prefix}{bw}{kind}{modifier}{number}{ending}"));
                        }
                    }
                }
            }
        }
    }
    for length in [0, 7, 112, 256, 257, 1024] {
        for tail in [
            "bestvideo*.1",
            "bestvideo*.1٢",
            "bestvideo*.",
            "best.0",
            "best.1\n",
        ] {
            samples.push(format!("{}{tail}", "bw".repeat(length)));
            samples.push(format!("{}{tail}", "🦀".repeat(length)));
        }
    }
    for length in [0, 1, 7, 112, 256, 257, 1024, 4096] {
        samples.push(format!("bestvideo*.1{}", "1".repeat(length)));
        samples.push(format!("bestvideo*.1{}", "٢".repeat(length)));
        samples.push(format!("bestvideo*.0{}", "1".repeat(length)));
        samples.push("1".repeat(length));
        samples.push(format!(
            "{}bestvideo*.1{}",
            "bw".repeat(length),
            "1".repeat(length)
        ));
        samples.push(format!("bestvideo*.{}", "0".repeat(length)));
    }
    samples
}

pub(crate) fn format_selector_string_screens() -> usize {
    let samples = format_selector_samples();
    string_screens(FormatSelector, &samples)
        + string_screens(FormatSelectorNfa, &samples)
        + string_screens(FormatSelectorReverse, &samples)
        + string_screens(FormatSelectorAscii, &samples)
        + string_screens_reference(FormatSelectorPython, &samples, true)
}

pub(crate) fn format_selector_byte_screens() -> usize {
    let mut samples: Vec<_> = format_selector_samples()
        .into_iter()
        .map(String::into_bytes)
        .collect();
    for prefix in [b"\xff".as_slice(), b"\xc0\xaf", b"\xf0\x9f"] {
        for tail in [
            b"best".as_slice(),
            b"bestvideo*.12",
            b"b.1",
            b"best.",
            b"best.1\n",
        ] {
            samples.push([prefix, tail].concat());
            samples.push([tail, prefix].concat());
        }
    }
    byte_screens(FormatSelectorBytes, &samples) + byte_screens(FormatSelectorBytesNfa, &samples)
}

#[test]
fn unbounded_primary_reverse_count_preserves_format_selector_string_operations() {
    assert_eq!(format_selector_string_screens(), 24940);
}

#[test]
fn unbounded_primary_reverse_count_preserves_format_selector_byte_operations() {
    assert_eq!(format_selector_byte_screens(), 10036);
}

fn anchored_keyword_samples() -> Vec<String> {
    let alphabet = [" ", "a", "b", "c", "é", "界", "\t", "!"];
    let mut samples = Vec::new();
    for length in 0..=4 {
        for mut index in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[index % alphabet.len()]);
                index /= alphabet.len();
            }
            samples.push(text);
        }
    }
    for prefix in ["", " ", "\t", "\u{2003}", "é", "é ", "!", " a"] {
        for suffix in [
            "create ",
            "alter\t",
            "truncate\n",
            "drop\u{2003}",
            "CREATE ",
            "createX",
            "X create ",
            "ac",
            "abc",
            "abbc",
            "abcc",
            "xyc",
            "界 ",
            "工具\t",
            "acabc",
            "abcabc",
        ] {
            samples.push(format!("{prefix}{suffix}"));
        }
    }
    for length in [0, 1, 7, 112, 256, 257, 1024, 4096] {
        for text in [
            format!("{}create ", " ".repeat(length)),
            format!("{}createX", " ".repeat(length)),
            format!("{}X create ", " ".repeat(length)),
            format!("{}drop\t", "\u{2003}".repeat(length)),
            format!("{}工具\t", "é".repeat(length)),
            format!("{}abc", " ".repeat(length)),
            format!("{}abc", "a".repeat(length)),
            " ".repeat(length),
        ] {
            samples.push(text);
        }
    }
    samples
}

pub(crate) fn anchored_keyword_string_screens() -> usize {
    let samples = anchored_keyword_samples();
    assert_eq!(AnchoredKeywordOverlap.count("abc"), 1);
    assert_eq!(AnchoredKeywordUnicode.count("éé工具\t"), 1);
    assert_eq!(AnchoredKeyword.count(" X create "), 0);
    string_screens(AnchoredKeyword, &samples)
        + string_screens(AnchoredKeywordAscii, &samples)
        + string_screens(AnchoredKeywordOverlap, &samples)
        + string_screens(AnchoredKeywordLazy, &samples)
        + string_screens(AnchoredKeywordUnicode, &samples)
        + string_screens(AnchoredKeywordFinite, &samples)
        + string_screens(AnchoredKeywordNfa, &samples)
        + string_screens(AnchoredKeywordFolded, &samples)
        + string_screens(AnchoredKeywordSharedFirst, &samples)
        + string_screens(AnchoredKeywordDistinct, &samples)
        + string_screens(AnchoredKeywordDistinctLazy, &samples)
        + string_screens(AnchoredKeywordDistinctFinite, &samples)
}

pub(crate) fn anchored_keyword_byte_screens() -> usize {
    let mut samples: Vec<_> = anchored_keyword_samples()
        .into_iter()
        .map(String::into_bytes)
        .collect();
    for prefix in [b"\xff".as_slice(), b" \xc0", b"\xc3\xa9"] {
        samples.push([prefix, b"create "].concat());
        samples.push([b"create ".as_slice(), prefix].concat());
    }
    byte_screens(AnchoredKeywordBytes, &samples)
}

#[test]
fn anchored_keywords_validate_the_unique_prefix_end_without_capture_publication() {
    assert_eq!(anchored_keyword_string_screens(), 58_476);
    assert_eq!(anchored_keyword_byte_screens(), 4_879);
}

pub(crate) fn anchored_record_string_screens() -> usize {
    let alphabet = [
        "a",
        "b",
        "\"",
        "begin x \"",
        "automatic vacuum of table \"",
        "é",
        "界",
        "\n",
    ];
    let mut samples = Vec::new();
    for length in 0..=4 {
        for mut index in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[index % alphabet.len()]);
                index /= alphabet.len();
            }
            samples.push(text);
        }
    }
    for text in [
        "begin x \"a\"",
        "begin y \"é\"\n界",
        "begin x \"\"later\"",
        "automatic vacuum of table \"a\"",
        "automatic aggressive analyze of table \"é\"tail",
        "automatic analyze of table \"a\nb\"\n",
        "automatic automatic vacuum of table \"a\"",
        "abx\"tail",
        "ab\"",
        "a\"",
        "工具 \"é\"tail",
        "begin a界tail",
        "BEGIN X \"a\"",
        "\0begin x \"a\"",
    ] {
        samples.push(text.to_owned());
    }
    for length in [0, 1, 4, 7, 112, 256, 257, 4096] {
        for text in [
            format!("begin x \"{}\"", "a".repeat(length)),
            format!("begin y \"{}\"\n", "é".repeat(length)),
            format!("begin x \"{}", "a".repeat(length)),
            format!("begin x \"\"{}", "a".repeat(length)),
            format!("begin x \"a\"{}", "a".repeat(length)),
            format!("automatic vacuum of table \"{}\"", "a".repeat(length)),
            format!(
                "automatic aggressive analyze of table \"{}\"tail",
                "é".repeat(length)
            ),
            format!("工具 \"{}\"\n", "界".repeat(length)),
        ] {
            samples.push(text);
        }
    }
    assert_eq!(AnchoredDelimitedRecord.count("begin x \"\"later\""), 0);
    assert_eq!(AnchoredDelimitedRecord.count("begin x \"a\"\ntail"), 1);
    assert_eq!(AnchoredDelimitedOverlap.count("ab\""), 1);
    string_screens(AnchoredAutomaticRecord, &samples)
        + string_screens(AnchoredDelimitedRecord, &samples)
        + string_screens(AnchoredDelimitedOverlap, &samples)
        + string_screens(AnchoredDelimitedUnicode, &samples)
        + string_screens(AnchoredDelimitedLazy, &samples)
        + string_screens(AnchoredDelimitedNullable, &samples)
        + string_screens(AnchoredDelimitedBounded, &samples)
        + string_screens(AnchoredDelimitedRestrictedTail, &samples)
        + string_screens(AnchoredDelimitedHighDelimiter, &samples)
        + string_screens(AnchoredDelimitedFolded, &samples)
        + string_screens(AnchoredDelimitedNfa, &samples)
        + string_screens(AnchoredDelimitedSinglePrefix, &samples)
}

#[test]
fn anchored_records_only_need_a_nonempty_field_and_its_first_delimiter() {
    assert_eq!(anchored_record_string_screens(), 57_108);
}

pub(crate) fn anchored_record_byte_screens() -> usize {
    let alphabet: &[&[u8]] = &[b"a", b"\"", b"begin x \"", b"\xff", b"\x80", b"\n"];
    let mut samples = Vec::new();
    for length in 0..=4 {
        for mut index in 0..alphabet.len().pow(length) {
            let mut text = Vec::new();
            for _ in 0..length {
                text.extend_from_slice(alphabet[index % alphabet.len()]);
                index /= alphabet.len();
            }
            samples.push(text);
        }
    }
    for bytes in [
        b"begin x \"\xff\"".as_slice(),
        b"begin x \"\x80\"\n\xff",
        b"begin x \"\"\xff\"",
        b"\xffbegin x \"a\"",
        b"begin x \"\xc3\xa9\"",
        b"begin x \"\xc0",
    ] {
        samples.push(bytes.to_vec());
    }
    byte_screens(AnchoredDelimitedBytes, &samples)
}

#[test]
fn byte_records_preserve_their_existing_count_route() {
    assert_eq!(anchored_record_byte_screens(), 1_561);
}

pub(crate) fn anchored_collection_string_screens() -> usize {
    let alphabet = ["a", "b", ">", "list<", "é", "界", "\\", "!"];
    let mut samples = Vec::new();
    for length in 0..=4 {
        for mut index in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[index % alphabet.len()]);
                index /= alphabet.len();
            }
            samples.push(text);
        }
    }
    for text in [
        "list<a>",
        "list<>a>",
        "list<aa>",
        "list<a>>",
        "non-empty-array<é>",
        "list<é >",
        "工具<界>",
        "ab>",
        "box:!a!",
        "bag:a!",
    ] {
        samples.push(text.to_owned());
    }
    for length in [0, 1, 4, 7, 112, 256, 257, 4096] {
        for text in [
            format!("list<{}a>", "!".repeat(length)),
            format!("array<{}é>", "界".repeat(length)),
            format!("list<{}>a>", "!".repeat(length)),
            format!("list<{}!>", "!".repeat(length)),
            format!("non-empty-list<{}\\>", "!".repeat(length)),
            format!("工具<{}界>", "!".repeat(length)),
        ] {
            samples.push(text);
        }
    }
    assert_eq!(AnchoredCollection.count("list<>a>"), 0);
    assert_eq!(AnchoredCollection.count("list<工具>"), 1);
    assert_eq!(AnchoredCollection.count("list<\\>"), 1);
    assert_eq!(AnchoredCollectionOverlap.count("ab>"), 1);
    string_screens(AnchoredCollection, &samples)
        + string_screens(AnchoredCollectionAscii, &samples)
        + string_screens(AnchoredCollectionGreedy, &samples)
        + string_screens(AnchoredCollectionOverlap, &samples)
        + string_screens(AnchoredCollectionUnicodePrefix, &samples)
        + string_screens(AnchoredCollectionOtherDelimiter, &samples)
        + string_screens(AnchoredCollectionBounded, &samples)
        + string_screens(AnchoredCollectionTerminalContainsDelimiter, &samples)
        + string_screens(AnchoredCollectionMultiline, &samples)
        + string_screens(AnchoredCollectionNfa, &samples)
}

#[test]
fn anchored_collections_validate_the_terminal_scalar_and_exclude_internal_delimiters() {
    assert_eq!(anchored_collection_string_screens(), 47_390);
}

pub(crate) fn numeric_keyword_suffix_string_screens() -> usize {
    let alphabet = [" ", "\t", "LIMIT", "TAKE", "1", ";", "\u{2003}", "１２"];
    let mut samples = Vec::new();
    for length in 0..=4 {
        for mut index in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[index % alphabet.len()]);
                index /= alphabet.len();
            }
            samples.push(text);
        }
    }
    for text in [
        " LIMIT 1;",
        " LIMIT 1; LIMIT 2;",
        " LIMIT 1;\n",
        "\u{2003}LIMIT\u{2003}１２３;",
        " LIMIT \u{0661}\u{0662};",
        " limit 1;",
        " LIMIT11",
        " LIMIT 11",
        " LIMIT 1X",
        "aaab1;",
        "aaabb1;",
        " 工具 １!",
        "\u{2003}界\u{2003}２!",
    ] {
        samples.push(text.to_owned());
    }
    for length in [0, 1, 4, 7, 112, 256, 257, 4096] {
        for text in [
            format!("{} LIMIT 1;", "!".repeat(length)),
            format!(" LIMIT {};", "1".repeat(length + 1)),
            format!(
                "{}LIMIT{}1;",
                " ".repeat(length + 1),
                " ".repeat(length + 1)
            ),
            format!("{} BAD {}1;", "!".repeat(length), "1".repeat(length)),
            format!("{} LIMIT 1X", "!".repeat(length)),
            format!("{}LIMIT\u{2003}１２３;", "\u{2003}".repeat(length + 1)),
        ] {
            samples.push(text);
        }
    }
    assert_eq!(NumericKeywordSuffix.count(" LIMIT 1; LIMIT 2;"), 1);
    assert_eq!(
        NumericKeywordSuffix.count("\u{2003}LIMIT\u{2003}１２３;"),
        1
    );
    assert_eq!(NumericKeywordSuffix.count(" LIMIT 1;\n"), 0);
    string_screens(NumericKeywordSuffix, &samples)
        + string_screens(NumericKeywordSuffixAscii, &samples)
        + string_screens(NumericKeywordSuffixLazy, &samples)
        + string_screens(NumericKeywordSuffixUnicode, &samples)
        + string_screens(NumericKeywordSuffixOverlap, &samples)
        + string_screens(NumericKeywordSuffixOverlappingRuns, &samples)
        + string_screens(NumericKeywordSuffixDigitMarker, &samples)
        + string_screens(NumericKeywordSuffixMultiline, &samples)
        + string_screens(NumericKeywordSuffixFolded, &samples)
        + string_screens(NumericKeywordSuffixNfa, &samples)
}

#[test]
fn numeric_keyword_suffixes_preserve_all_public_match_operations() {
    assert_eq!(numeric_keyword_suffix_string_screens(), 47_420);
}

pub(crate) fn repeated_suffix_string_screens() -> usize {
    let alphabet = ["\n", "\r", " ", "\t", "\u{2003}", "a", ";", "!"];
    let mut samples = Vec::new();
    for length in 0..=4 {
        for mut index in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[index % alphabet.len()]);
                index /= alphabet.len();
            }
            samples.push(text);
        }
    }
    for text in [
        "\n",
        "\r ",
        "\n \r\t",
        "\n\u{2003}",
        "\n\u{0085}\u{00a0}",
        "\nX",
        ";ab",
        ";ab;ab",
        ":aaaaab",
        ";ab;abab",
        "\n \r !",
        "\n \r\u{2003}",
    ] {
        samples.push(text.to_owned());
    }
    for length in [0, 1, 4, 7, 112, 256, 257, 4096] {
        for text in [
            format!("{}\n ", "!".repeat(length)),
            format!("\n{}", " ".repeat(length + 1)),
            format!("\n{}", "\u{2003}".repeat(length + 1)),
            format!("\n{}X", " ".repeat(length)),
            "\n \r\t".repeat(length + 1),
            format!(";{}", "ab".repeat(length + 1)),
        ] {
            samples.push(text);
        }
    }
    assert_eq!(RepeatedNewlineTail.count("\n \r\t"), 1);
    assert_eq!(RepeatedNewlineTail.count("\n\u{2003}"), 1);
    assert_eq!(RepeatedNewlineTail.count("\n \r !"), 0);
    assert_eq!(RepeatedDelimiterTailTwice.count(";ab"), 0);
    string_screens(RepeatedNewlineTail, &samples)
        + string_screens(RepeatedNewlineTailAscii, &samples)
        + string_screens(RepeatedNewlineTailLazy, &samples)
        + string_screens(RepeatedDelimiterTail, &samples)
        + string_screens(RepeatedDelimiterTailOverlap, &samples)
        + string_screens(RepeatedDelimiterTailBounded, &samples)
        + string_screens(RepeatedDelimiterTailTwice, &samples)
        + string_screens(RepeatedNewlineTailMultiline, &samples)
        + string_screens(RepeatedNewlineTailNfa, &samples)
}

#[test]
fn repeated_delimiter_suffixes_preserve_all_public_match_operations() {
    assert_eq!(repeated_suffix_string_screens(), 42_669);
}

pub(crate) fn field_chain_string_screens() -> usize {
    let alphabet = ["a", " ", "\t", "\u{2003}", "界", "'", "*", "/", "="];
    let mut samples = Vec::new();
    for length in 0..=3 {
        for mut index in 0..alphabet.len().pow(length) {
            let mut field = String::new();
            for _ in 0..length {
                field.push_str(alphabet[index % alphabet.len()]);
                index /= alphabet.len();
            }
            for text in [
                format!("//# sourceMappingURL={field} "),
                format!("/*@ sourceMappingURL={field} */ "),
                format!("//# sourceURL={field} "),
                format!("/*@ sourceURL={field} */ "),
                format!("!; tag={field} "),
                format!("@: label={field} "),
            ] {
                samples.push(text);
            }
        }
    }
    for length in [0, 1, 7, 112, 256, 257, 511, 512, 1023, 1024, 4096] {
        for text in [
            format!(
                "//# sourceMappingURL={}sourceMappingURL=a.js ",
                "a".repeat(length)
            ),
            format!(
                "/*# sourceMappingURL={}sourceMappingURL=a.js */ ",
                "a".repeat(length)
            ),
            format!("//# sourceURL={}sourceURL=a.js ", "a".repeat(length)),
            format!("/*# sourceURL={}sourceURL=a.js */ ", "a".repeat(length)),
            format!("//#{}sourceMappingURL=a.js ", " ".repeat(length)),
            format!("//# sourceMappingURL=a.js{}", " ".repeat(length + 1)),
            format!("//# sourceMappingURL={} ", "界".repeat(length + 1)),
            format!("//# sourceMappingURL={} ", "\u{2003}".repeat(length)),
            format!("//# sourceMappingURL={}X", "a".repeat(length)),
            format!("/*# sourceMappingURL={} *X", "a".repeat(length)),
            format!("{}//# sourceMappingURL=a.js ", "!".repeat(length)),
            format!("!; tag={}tag=value ", "a".repeat(length)),
            format!("@: label={}label=value ", "a".repeat(length)),
            format!("!; tag=value{}", "\u{2003}".repeat(length + 1)),
            format!("!; tag={} value ", "a".repeat(length)),
            format!("!;{}tag=value ", " ".repeat(length)),
        ] {
            samples.push(text);
        }
    }
    assert_eq!(
        SourceMapSuffix.count("//# sourceMappingURL=sourceMappingURL=a.js "),
        1
    );
    assert_eq!(AlternateFieldChains.count("!; tag=tag=value "), 1);
    assert_eq!(SourceMapSuffix.count("/*# sourceMappingURL=a.js *X"), 0);
    string_screens(SourceMapSuffix, &samples)
        + string_screens(SourceMapSuffixAscii, &samples)
        + string_screens(AlternateFieldChains, &samples)
        + string_screens(AlternateFieldChainsLazy, &samples)
}

#[test]
fn reverse_field_chains_preserve_all_public_match_operations() {
    assert_eq!(field_chain_string_screens(), 20_384);
}

pub(crate) fn optional_separator_pair_string_screens() -> usize {
    let alphabet = ["+", "-", ":", "0", "1", "١", "!", "a"];
    let mut samples = Vec::new();
    for length in 0..=4 {
        for mut index in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[index % alphabet.len()]);
                index /= alphabet.len();
            }
            samples.push(text);
        }
    }
    for length in [0, 1, 7, 112, 256, 257, 511, 512, 1023, 1024, 4096] {
        for text in [
            format!("+{}:12", "1".repeat(length + 1)),
            format!("+12:{}", "1".repeat(length + 1)),
            format!("+{}", "1".repeat(length + 2)),
            format!("+{}:12", "١".repeat(length + 1)),
            format!("+12:{}", "١".repeat(length + 1)),
            format!("+{}", "١".repeat(length + 2)),
            format!("+{}:12", "𝟙".repeat(length + 1)),
            format!("+12:{}", "１".repeat(length + 1)),
            format!("{}+12:34", "x".repeat(length)),
            format!("+12:{}x", "1".repeat(length)),
            format!("+{}::12", "1".repeat(length)),
            format!("+12:{}²", "1".repeat(length)),
            format!("~{}/12", "1".repeat(length + 1)),
            format!("~12/{}", "1".repeat(length + 1)),
            format!("~{}", "1".repeat(length + 2)),
            format!("+{}", "1:2".repeat(length + 1)),
        ] {
            samples.push(text);
        }
    }
    assert_eq!(OptionalSeparatorPair.count("+1"), 0);
    assert_eq!(OptionalSeparatorPair.count("+12"), 1);
    assert_eq!(OptionalSeparatorPair.count("+١٢"), 1);
    assert_eq!(OptionalSeparatorPair.count("+1:2"), 1);
    assert_eq!(OptionalSeparatorPair.count("+1::2"), 0);
    string_screens(OptionalSeparatorPair, &samples)
        + string_screens(OptionalSeparatorPairAscii, &samples)
        + string_screens(OptionalSeparatorPairLazy, &samples)
        + string_screens(OptionalSeparatorPairBounded, &samples)
        + string_screens(OptionalSeparatorPairMinimum, &samples)
        + string_screens(OptionalSeparatorPairUnequal, &samples)
        + string_screens(OptionalSeparatorPairOverlap, &samples)
        + string_screens(OptionalSeparatorPairNfa, &samples)
}

#[test]
fn optional_separator_pairs_preserve_all_public_match_operations() {
    assert_eq!(optional_separator_pair_string_screens(), 38_856);
}

pub(crate) fn segmented_suffix_string_screens() -> usize {
    let alphabet = ["_", "-", "v", ".", "1", "a", "١", "!"];
    let mut samples = Vec::new();
    for length in 0..=4 {
        for mut index in 0..alphabet.len().pow(length) {
            let mut text = String::new();
            for _ in 0..length {
                text.push_str(alphabet[index % alphabet.len()]);
                index /= alphabet.len();
            }
            samples.push(text);
        }
    }
    for length in [0, 1, 7, 112, 256, 257, 511, 512, 1023, 1024, 4096] {
        for text in [
            format!("_v{}", "1".repeat(length + 1)),
            format!("_v1-{}", "a".repeat(length + 1)),
            format!("_v1{}", ".2".repeat(length + 1)),
            format!("_v1{}", ".22".repeat(length + 1)),
            format!("{}-v1.2-rc.3", "x".repeat(length)),
            format!("_v{}", "١".repeat(length + 1)),
            format!("_v1-rc.{}", "١".repeat(length + 1)),
            format!("_v{}-rc.3", "𝟙".repeat(length + 1)),
            format!("_v1-{}", "1".repeat(length + 1)),
            format!("_v1-rc{}", "1".repeat(length + 1)),
            format!("_v1-{}-rc", "1".repeat(length + 1)),
            format!("_v1-{}x", "1".repeat(length + 1)),
            format!("_v1.{}-rc.3", "1".repeat(length + 1)),
            format!("_v1.{}..2", "1".repeat(length + 1)),
            format!("~r{}", "1".repeat(length + 1)),
            format!("~r1#{}", "a".repeat(length + 1)),
            format!("~r1{}", "/22".repeat(length + 1)),
            format!("_v1-rc.{}!", "1".repeat(length + 1)),
        ] {
            samples.push(text);
        }
    }
    for text in [
        "_1-22",
        "_1-rc",
        "_1-rc.22",
        "_1.2.3",
        "_1.",
        "_1..2",
        "_1-rc.2.3",
        "_1-١",
        "_1-rc.١",
        "_v",
        "_1--rc",
        "_1-x-x",
    ] {
        samples.push(text.to_owned());
    }
    assert_eq!(SegmentedVersionSuffix.count("_1-22"), 1);
    assert_eq!(SegmentedVersionSuffix.count("_1-rc.١"), 1);
    assert_eq!(SegmentedVersionSuffix.count("_1-rc.2.3"), 0);
    assert_eq!(SegmentedVersionSuffix.count("_1..2"), 0);
    string_screens(SegmentedVersionSuffix, &samples)
        + string_screens(SegmentedVersionSuffixAscii, &samples)
        + string_screens(SegmentedVersionSuffixLazy, &samples)
        + string_screens(SegmentedVersionSuffixBounded, &samples)
        + string_screens(SegmentedVersionSuffixMinimum, &samples)
        + string_screens(SegmentedVersionSuffixUnequal, &samples)
        + string_screens(SegmentedVersionSuffixOverlap, &samples)
        + string_screens(SegmentedVersionSuffixNfa, &samples)
}

#[test]
fn segmented_suffixes_preserve_all_public_match_operations() {
    assert_eq!(segmented_suffix_string_screens(), 39_128);
}
