#![allow(missing_docs, reason = "test code")]

use std::sync::OnceLock;

use regexity::_private::{
    DelimitedField, FixedFieldBranch, FixedFieldPiece, Substring, count_delimited_fields,
    count_fixed_field_sequence, count_fixed_opener_field_sequences, count_fixed_single_fields,
};
use regexity::{Regex, regex};
use std::iter;

#[test]
fn shared_punctuation_openers_preserve_partial_and_late_matches() {
    regex!(
        Status,
        r"\[GNUPG:] (GOODSIG|BADSIG|EXPSIG|EXPKEYSIG|REVKEYSIG|ERRSIG) ([0-9A-F]+) ",
        dialect = Rust
    );
    for padding in [0, 1, 31, 63, 64, 65, 255, 256, 4096] {
        for sample in [
            "",
            "[",
            "[GNUPG:] ",
            "[GNUPG:] GOODSIG ",
            "[GNUPG:] GOODSIG ABC ",
            "[GNUPG:] BADSIG 123 [GNUPG:] EXPSIG F ",
            "[GNUPG:] EXPKEYSIG 0 [GNUPG:] REVKEYSIG A ",
            "[GNUPG:] ERRSIG A0 ",
            "[GNUPG:] GOODSIG abc [GNUPG:] ERRSIG F ",
            "[GNUPG:] UNKNOWN FF ",
            "[GNUPG:] GOODSIG \u{ff11} ",
            "[GNUPG:] GOODSIG A",
        ] {
            let haystack = format!("{}{sample}", "x".repeat(padding));
            assert_reference_count(&Status, Status.as_str(), &haystack);
            let haystack = format!("{}{sample}", "[GNUPG:] INVALID ".repeat(padding));
            assert_reference_count(&Status, Status.as_str(), &haystack);
        }
    }
}

#[test]
fn word_prefix_dfa_counts_preserve_partial_dense_and_unicode_matches() {
    regex!(Version, r"version (\d[\.\d+]+)", dialect = Rust);
    regex!(Edition, r"edition (\d[\.\d+]+)", dialect = Rust);
    for padding in [0, 1, 7, 8, 15, 16, 31, 32, 63, 64, 65, 255, 256, 257, 4096] {
        for sample in [
            "",
            "version ",
            "version 1",
            "version 1.2",
            "version 12+3 version 4..5",
            "version x version 6.7",
            "ver version 8.9",
            "version \u{667}.\u{ff12}",
            "version \u{1f600} version 1.2",
            "edition 1.2",
            "edition \u{667}+\u{ff12} edition 3.4",
            "edition x edition 5.6",
        ] {
            let haystack = format!("{}{sample}", "v".repeat(padding));
            assert_reference_count(&Version, Version.as_str(), &haystack);
            assert_reference_count(&Edition, Edition.as_str(), &haystack);
            for partial in ["vabcdef ", "editiun "] {
                let haystack = format!("{}version 1.2 edition 3.4", partial.repeat(128));
                assert_reference_count(&Version, Version.as_str(), &haystack);
                assert_reference_count(&Edition, Edition.as_str(), &haystack);
            }
        }
    }
    let haystack = format!(
        "{}version 1.2 edition 3.4",
        "version ( edition ( ".repeat(4096)
    );
    assert_reference_count(&Version, Version.as_str(), &haystack);
    assert_reference_count(&Edition, Edition.as_str(), &haystack);
}

#[test]
fn long_optional_prefix_tails_preserve_early_late_and_unicode_matches() {
    regex!(Listening, r"listening on (https?://[^\s]+)", dialect = Rust);
    regex!(Incoming, r"listening in (https?://[^\s]+)", dialect = Rust);
    for padding in [0, 1, 15, 16, 63, 64, 255, 256, 257, 4096] {
        for sample in [
            "",
            "listening on (https?://",
            "listening on http",
            "listening on http://",
            "listening on http://a",
            "listening on https://a",
            "listening on httpx://a",
            "listening on https://a listening on http://b",
            "listening on http://alistening on https://b",
            "listening on https://café\u{2007}listening on http://世界",
            "listening on (listening on https://a",
            "listening in http://a",
            "listening in https://世界 listening in http://b",
            "listening in httpx://a listening in https://b",
        ] {
            let haystack = format!("{}{sample}", "!".repeat(padding));
            assert_reference_count(&Listening, Listening.as_str(), &haystack);
            assert_reference_count(&Incoming, Incoming.as_str(), &haystack);
        }
    }
}

#[test]
fn unicode_numeric_opener_guards_preserve_partial_and_late_matches() {
    regex!(Units, r"\.(\d+[BHSD])", dialect = Rust);
    regex!(Tags, r"#(\d+[QTZX])", dialect = Rust);
    for padding in [0, 1, 31, 32, 63, 64, 65, 255, 256, 257, 4096] {
        for sample in [
            "",
            ".",
            ".B",
            ".1",
            ".1B.22S",
            "..1B",
            ".x.1B",
            ".1.2B",
            ".5G.6R.7B",
            ".\u{667}B",
            ".\u{ff11}\u{ff12}S",
            ".\u{1f600}.3D",
            ".\u{667}X.4H",
            "#1T#22Z",
            "#3Q#44X",
            "#5U#6Y#7T",
            "##1T",
            "#\u{667}Z",
            "#\u{1f600}#3T",
        ] {
            let haystack = format!("{}{sample}", "!".repeat(padding));
            assert_reference_count(&Units, Units.as_str(), &haystack);
            assert_reference_count(&Tags, Tags.as_str(), &haystack);
        }
    }
    for sample in [
        ".",
        ".x",
        ".5G",
        ".\u{1f600}",
        "#",
        "#x",
        "#5U",
        "#\u{1f600}",
    ] {
        let haystack = format!("{}.7B#8Z", sample.repeat(4096));
        assert_reference_count(&Units, Units.as_str(), &haystack);
        assert_reference_count(&Tags, Tags.as_str(), &haystack);
    }
}

#[test]
fn nested_fixed_terminal_alternatives_preserve_priority_and_unicode_width() {
    regex!(ShortFirst, r"uv(7|\d{3})", dialect = Rust);
    regex!(LongFirst, r"uv(\d{3}|7)", dialect = Rust);
    regex!(Continuation, r"uv(?:7|\d{3})\d{2}", dialect = Rust);
    regex!(OverlapShort, r"uv(7|[a-z0-9]{3})", dialect = Rust);
    regex!(OverlapLong, r"uv([a-z0-9]{3}|7)", dialect = Rust);
    fn check(matcher: &impl Regex) {
        for padding in [0, 1, 63, 64, 65, 257] {
            for sample in [
                "",
                "uv",
                "uv7",
                "uv777",
                "uv7123",
                "uv7uv7",
                "uv7uv7uv7",
                "uv12uv7",
                "uv12345",
                "uv000000",
                "uv\u{667}\u{668}\u{669}",
                "uv\u{ff11}\u{ff12}\u{ff13}",
                "uv\u{ff11}\u{ff12}",
                "uv77uv\u{667}\u{668}\u{669}",
                "uvuv123",
                "\0uv123\u{1f642}uv7",
                "uv712uv12345uv\u{667}\u{668}\u{669}",
            ] {
                let haystack = format!("{}{sample}", "!".repeat(padding));
                assert_reference_count(matcher, matcher.as_str(), &haystack);
                assert_eq!(
                    matcher.count(&haystack),
                    matcher.find_iter(&haystack).count(),
                    "{}: {haystack:?}",
                    matcher.as_str()
                );
            }
        }
        for repeated in ["uv", "uvu", "uv!"] {
            let haystack = format!(
                "{}uv\u{667}\u{668}\u{669}uv7{}",
                repeated.repeat(256),
                repeated.repeat(256)
            );
            assert_reference_count(matcher, matcher.as_str(), &haystack);
            assert_eq!(
                matcher.count(&haystack),
                matcher.find_iter(&haystack).count(),
                "{}: {haystack:?}",
                matcher.as_str()
            );
        }
    }
    check(&ShortFirst);
    check(&LongFirst);
    check(&Continuation);
    check(&OverlapShort);
    check(&OverlapLong);
}

#[test]
fn single_byte_field_openers_keep_late_overlapping_and_unicode_candidates() {
    regex!(AtFields, r"@([g-p])([m-r])", dialect = Rust);
    regex!(TildeFields, r"~[q-v][g-l]", dialect = Rust);
    for padding in [0, 62, 63, 64, 65, 257, 4096] {
        for sample in [
            "",
            "@",
            "@g",
            "@gm",
            "@gm@pn",
            "@@gm",
            "@x@gm",
            "@g@gm",
            "~qg~vl",
            "~~qg",
            "~q~qg",
            "@gm\0~qg",
            "\u{e9}@gm\u{1f600}~qg",
        ] {
            let haystack = format!("{}{sample}", "!".repeat(padding));
            assert_reference_count(&AtFields, AtFields.as_str(), &haystack);
            assert_reference_count(&TildeFields, TildeFields.as_str(), &haystack);
            assert_count_matches_find(&AtFields, &haystack);
            assert_count_matches_find(&TildeFields, &haystack);
        }
    }
}

#[test]
fn short_ascii_terminated_fields_keep_bounds_unicode_and_overlapping_prefixes() {
    for ascii_only in [false, true] {
        for (min, max, repetition) in [(0, usize::MAX, "*"), (1, usize::MAX, "+"), (2, 3, "{2,3}")]
        {
            let class = if ascii_only {
                r"[\x00-\x3a\x3c-\x7f]"
            } else {
                r"[^;界]"
            };
            let reference = regex::Regex::new(&format!("<q>{class}{repetition};"))
                .expect("test fixture must compile or produce the expected match");
            let finder = OnceLock::new();
            for padding in [0, 256] {
                for item in [
                    "",
                    "<q>",
                    "<q>;",
                    "<q>ab;",
                    "<q>ab;<q>cd;",
                    "<q><q>;",
                    "<q>toolong<q>ab;",
                    "<q>toolong;<q>ab;",
                    "<q>\0\u{7f};",
                    "<q>🙂;<q>界;",
                    "<q>界<q>ab;",
                    "<q>ab\ncd;",
                ] {
                    let haystack = format!("{}{item}", "!".repeat(padding));
                    assert_eq!(
                        count_fixed_single_fields(
                            haystack.as_bytes(),
                            b"<q>",
                            b";",
                            u128::MAX ^ (1u128 << b';'),
                            ascii_only,
                            min,
                            max,
                            |character| character != ';' && character != '界',
                            &finder,
                        ),
                        reference.find_iter(&haystack).count(),
                        "ascii_only={ascii_only}, bounds={min}..={max}, {haystack:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn optional_first_fields_reject_ascii_without_losing_empty_and_unicode_matches() {
    const WHITESPACE: FixedFieldPiece = FixedFieldPiece::Run {
        ascii_mask: (1u128 << b' ')
            | (1u128 << b'\t')
            | (1u128 << b'\n')
            | (1u128 << 0x0b)
            | (1u128 << 0x0c)
            | (1u128 << b'\r'),
        ascii_only: false,
        min: 0,
        max: usize::MAX,
        predicate: char::is_whitespace,
    };
    let pieces = [
        WHITESPACE,
        FixedFieldPiece::Literal(b"<value>"),
        WHITESPACE,
        FixedFieldPiece::Literal(b":"),
    ];
    let finder = OnceLock::new();
    let reference = regex::Regex::new(r"<k>\s*<value>\s*:")
        .expect("test fixture must compile or produce the expected match");
    for haystack in [
        "",
        "<k>",
        r"<k>\s*<value>\s*:",
        "<k><value>:",
        "<k> <value> :",
        "<k>\u{2003}<value>\u{a0}:",
        "<k>\n<value>\r\n:",
        "<k>\u{b}<value>\u{c}:",
        "<k>bad <k><value>: <k> <value>:",
        "<k><value><k><value>:",
    ] {
        assert_eq!(
            count_fixed_field_sequence(haystack.as_bytes(), b"<k>", &pieces, &finder),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}

regex!(
    DelimitedPath,
    r"(.*?)/services/vendor.product/containers/(?<name>[^/]+)/records/(?<record>[^/]+)",
    dialect = Rust
);
regex!(
    DelimitedRecord,
    r"start-marker;(?<field>[^;]+);completion-marker",
    dialect = Rust
);
regex!(
    ContextualNumericRecord,
    r"rev[ab][-_. ]\d+[-_. ](?:(?:(?:72|144|288)[xy]|)[-_. ])?Api\-?tail",
    dialect = Rust
);
regex!(ContextualUnicodeRun, r"([\s-])Ж+([)\]])", dialect = Rust);
regex!(
    AuxiliaryNoticeContext,
    r"(?<notice>//\s+Author \(C\) \d{3}.+(?:permission is granted).+END OF TERMS\.)",
    dialect = Rust
);
regex!(
    AuxiliaryQuotedContext,
    r#"(?:DEFINE (?:UNIQUE )?KEY|RESTRICTION)\s+"([^"]+)""#,
    dialect = Rust
);
regex!(
    NestedLiteralPrefix,
    r"\b((?:pack|bundle):\S+) near ",
    dialect = Rust
);
regex!(
    LazyWrappedLiteral,
    r"(.*?)/services/vendor\.security.*?",
    dialect = Rust
);
regex!(
    LazyWrappedRecord,
    r"(.*?)/services/vendor.security.*?",
    dialect = Rust
);
regex!(
    LazyWrappedAlternatives,
    r"([xy]{0,3}?)(?:ax|ay)z*?",
    dialect = Rust
);
regex!(BranchLocalLazyPrefix, r"(?:x*?ab|x)", dialect = Rust);
regex!(
    LazyWrappedSingleField,
    r"(.*?)/tenants/(?<tenant>\S+)/groups/(.*?)",
    dialect = Rust
);
regex!(
    PrefixTag,
    r"(?i)<(/?\w+/\w+|/[\w ]+/|/?(article|aside|header|%)\b)",
    dialect = Rust
);
regex!(
    PrefixAddress,
    r"\[((?:[A-Fa-f0-9]{1,3}:){2,5}[A-Fa-f0-9]{1,3}|::[A-Fa-f0-9]{1,4})\]",
    dialect = Rust
);
regex!(
    PrefixAttributeTag,
    r#"<\w+((\s+[^"'>/=\s]+(\s*=\s*(?:".*?"|'.*?'|[^'">\s]+))?)+\s*|\s*)/?>"#,
    dialect = Rust
);
regex!(
    RepeatedByteContexts,
    r"(?:[a-z]!\b){2,4}(?:2[0-4]|[01]?[0-9])",
    dialect = Rust
);
regex!(
    BranchSuffixContext,
    r"[A-Za-z]*at (.+)(\[[^\]]+\]|<[^>]+>(?: \d+)?)AFTER[xy]",
    dialect = Rust
);
regex!(
    DeepPrefixRecord,
    r"\b(?:[A-F0-9]{2}[:_]){8}[A-F0-9]{2}\b",
    dialect = Rust
);
regex!(
    StreamDescriptor,
    r#"\[(?:input|source) :: \w+\] +"(.+)""#,
    dialect = Rust
);

#[test]
fn cached_separator_checks_follow_terminal_unicode_backtracking() {
    let finder = Substring::new(b"{");
    let fields = [
        DelimitedField {
            ascii_mask: (1u128 << b' ') | (1u128 << b'.'),
            min: 0,
            max: usize::MAX,
            predicate: |character| matches!(character, ' ' | '.'),
        },
        DelimitedField {
            ascii_mask: (1u128 << b'-') | (1u128 << b' ') | (1u128 << b'.') | (1u128 << b'_'),
            min: 1,
            max: 1,
            predicate: |character| matches!(character, '-' | ' ' | '.' | '_'),
        },
        DelimitedField {
            ascii_mask: !(1u128 << b'!'),
            min: 0,
            max: usize::MAX,
            predicate: |character| character != '!',
        },
    ];
    let separators: &[&[u8]] = &[b"Epoch", b"Day", b"}"];
    let reference = regex::Regex::new(r"\{[ .]*Epoch[- ._]Day[^!]*\}")
        .expect("test fixture must compile or produce the expected match");
    for text in [
        "",
        "{Epoch Day}",
        "{ .Epoch-Day界}}",
        "{Epoch Day}界🙂no closer here",
        "{Epoch_Day界}!{Epoch.Day🙂}!",
        "{Epoch Day界",
        "{Epoch!Day}",
        "{Epoch XDay}",
        "{E",
        "{Epo",
        "{Epoch Da}",
        "{Epoch Day界}!{ .Epoch!Day}!{Epoch-Day🙂}",
        "{Epoch Dayone} trailing {Epoch Daytwo}",
    ] {
        assert_eq!(
            count_delimited_fields(text.as_bytes(), &finder, 1, b'{', 0, &fields, separators),
            reference.find_iter(text).count(),
            "{text:?}",
        );
    }
}

#[test]
fn deeper_prefix_proofs_keep_full_records_and_unicode_boundaries() {
    let reference = regex::Regex::new(DeepPrefixRecord.as_str())
        .expect("test fixture must compile or produce the expected match");
    let valid = format!("{}AB", "AB_CD:".repeat(4));
    for text in [
        String::new(),
        DeepPrefixRecord.as_str().to_owned(),
        "AB:CD:E?".to_owned(),
        valid.clone(),
        format!("({valid})"),
        format!("界{valid}"),
        format!("{valid}界"),
        format!("{} {valid}", "AB:CD:E? ".repeat(128)),
    ] {
        assert_eq!(
            DeepPrefixRecord.count(&text),
            reference.find_iter(&text).count(),
            "{text:?}",
        );
        assert_eq!(
            DeepPrefixRecord
                .find_iter(&text)
                .map(|matched| matched.range())
                .collect::<Vec<_>>(),
            reference
                .find_iter(&text)
                .map(|matched| matched.range())
                .collect::<Vec<_>>(),
            "{text:?}",
        );
    }
}

#[test]
fn selective_start_prefixes_preserve_contexts_and_stream_names() {
    let reference = regex::Regex::new(StreamDescriptor.as_str())
        .expect("test fixture must compile or produce the expected match");
    for text in [
        "",
        StreamDescriptor.as_str(),
        r#"[source :: item] "stream""#,
        r#"[input :: item] "new""#,
        r#"[source :: Μέρα] "café""#,
        r#"[other :: item] "stream""#,
        r#"[source :: item] "one" [input :: next] "two""#,
    ] {
        assert_eq!(
            StreamDescriptor.count(text),
            reference.find_iter(text).count(),
            "{text:?}",
        );
        assert_eq!(
            StreamDescriptor
                .find_iter(text)
                .map(|matched| matched.range())
                .collect::<Vec<_>>(),
            reference
                .find_iter(text)
                .map(|matched| matched.range())
                .collect::<Vec<_>>(),
            "{text:?}",
        );
    }
}

#[test]
fn alternative_suffix_contexts_preserve_record_extents_and_capture_priority() {
    let reference = regex::Regex::new(BranchSuffixContext.as_str())
        .expect("test fixture must compile or produce the expected match");
    for text in [
        "",
        BranchSuffixContext.as_str(),
        "at method[12]AFTERx",
        "at method<23>AFTERy",
        "at method<23> 12AFTERx",
        "at method<23> ١٢AFTERx",
        "at method[12]AFTERx at other<34>AFTERy",
        "at method[12])AFTERx",
        "at method<23>)AFTERy",
        "界at método<23>AFTERx",
    ] {
        assert_eq!(
            BranchSuffixContext.count(text),
            reference.find_iter(text).count(),
            "{text:?}",
        );
        let ours = BranchSuffixContext.captures(text);
        let theirs = reference.captures(text);
        for group in 0..BranchSuffixContext.captures_len() {
            assert_eq!(
                ours.as_ref()
                    .and_then(|captures| captures.get(group))
                    .map(|matched| matched.range()),
                theirs
                    .as_ref()
                    .and_then(|captures| captures.get(group))
                    .map(|matched| matched.range()),
                "{text:?}, group {group}",
            );
        }
    }
}

#[test]
fn mandatory_pairs_preserve_repeat_boundaries_and_last_copy_contexts() {
    let reference = regex::Regex::new(RepeatedByteContexts.as_str())
        .expect("test fixture must compile or produce the expected match");
    let noise = "nearby! punctuation! Ж! not-a-record! ".repeat(512);
    for text in [
        String::new(),
        RepeatedByteContexts.as_str().to_owned(),
        "a!b!1".to_owned(),
        "a!b!c!23".to_owned(),
        "a!b!c!d!19".to_owned(),
        "a!b!c!2xx".to_owned(),
        "界a!b!23 café".to_owned(),
        noise.clone(),
        format!("{noise}a!b!24"),
        format!("{noise}a!b!c!d!23"),
    ] {
        assert_eq!(
            RepeatedByteContexts.count(&text),
            reference.find_iter(&text).count(),
            "{text:?}",
        );
        assert_eq!(
            RepeatedByteContexts
                .find_iter(&text)
                .map(|matched| matched.range())
                .collect::<Vec<_>>(),
            reference
                .find_iter(&text)
                .map(|matched| matched.range())
                .collect::<Vec<_>>(),
            "{text:?}",
        );
    }
}

#[test]
fn native_prefix_entries_preserve_tag_counts_find_ranges_and_captures() {
    let reference = regex::Regex::new(PrefixAttributeTag.as_str())
        .expect("test fixture must compile or produce the expected match");
    let check = |text: &str| {
        assert_eq!(
            PrefixAttributeTag.count(text),
            reference.find_iter(text).count(),
            "{text:?}",
        );
        assert_eq!(
            PrefixAttributeTag
                .find_iter(text)
                .map(|matched| matched.range())
                .collect::<Vec<_>>(),
            reference
                .find_iter(text)
                .map(|matched| matched.range())
                .collect::<Vec<_>>(),
            "{text:?}",
        );
        let ours = PrefixAttributeTag.captures(text);
        let theirs = reference.captures(text);
        for group in 0..PrefixAttributeTag.captures_len() {
            assert_eq!(
                ours.as_ref()
                    .and_then(|captures| captures.get(group))
                    .map(|matched| matched.range()),
                theirs
                    .as_ref()
                    .and_then(|captures| captures.get(group))
                    .map(|matched| matched.range()),
                "{text:?}, group {group}",
            );
        }
    };
    for text in [
        "",
        PrefixAttributeTag.as_str(),
        "<",
        "<(",
        "<>",
        "</a>",
        "<a/>",
        "<a x='1'> <Ж title=\"界\">",
        "<a x='unterminated > <b/>",
        "<a\n data-value=word /> <世界 checked>",
        "<a x='\n'> <b x=\"value\">",
    ] {
        check(text);
    }
    for length in [31, 32, 63, 64, 255, 256, 257, 4_095, 4_096, 4_097] {
        check(&format!("{}<\\w?> <Ж x='y'>", "x".repeat(length)));
    }
}

#[test]
fn greedy_single_fields_preserve_overlapping_suffixes_and_unicode() {
    let pattern = LazyWrappedSingleField.as_str();
    for text in [
        "",
        pattern,
        "/tenants/a/groups/",
        "/tenants/Ж/groups/",
        "/tenants/a/groups/x/groups/",
        "/tenants/a/groups/ /tenants/b/groups/",
        "/tenants/a/groups//tenants/b/groups/",
        "/tenants/\u{2003}/groups/",
    ] {
        assert_reference_count(&LazyWrappedSingleField, pattern, text);
    }
    for length in [7, 8, 31, 32, 33, 63, 64, 65, 255, 256, 257, 4_096] {
        for tail in ["", "éЖ界", "é\u{2003}"] {
            assert_reference_count(
                &LazyWrappedSingleField,
                pattern,
                &format!("/tenants/{}{tail}/groups/", "a".repeat(length)),
            );
        }
    }
}

#[test]
fn short_prefix_masks_preserve_unicode_short_branches_and_search_offsets() {
    for text in [
        "",
        PrefixTag.as_str(),
        "<",
        "<(",
        "<foo/bar",
        "</Ж/世界",
        "<article> </ASIDE> <header> <%x",
        "<(/? <foo/bar <(/? </hello world/",
        "<界/café </Ж/世界 <article>",
    ] {
        assert_reference_count(&PrefixTag, PrefixTag.as_str(), text);
    }
    for text in [
        "",
        PrefixAddress.as_str(),
        "[",
        "[A-",
        "[::a]",
        "[A:B:1]",
        "[::abcd] [abc:0f:123]",
        "[A-Fa-f0-9] [::abcd] [bad:face:1]",
        "[1:2] [1234:2:3] [::] [::abcde]",
    ] {
        assert_reference_count(&PrefixAddress, PrefixAddress.as_str(), text);
    }
    for length in [64, 255, 256, 257, 4_096] {
        for suffix in ["<(", "<article>", "</Ж/世界"] {
            assert_reference_count(
                &PrefixTag,
                PrefixTag.as_str(),
                &format!("{}{suffix}", "x".repeat(length)),
            );
        }
        for suffix in ["[A-", "[::abcd]", "[abc:0f:123]"] {
            assert_reference_count(
                &PrefixAddress,
                PrefixAddress.as_str(),
                &format!("{}{suffix}", "x".repeat(length)),
            );
        }
    }
}

#[test]
fn count_neutral_lazy_edges_preserve_original_counts_and_find_spans() {
    let pattern = LazyWrappedLiteral.as_str();
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for text in [
        "",
        pattern,
        "prefix/services/vendor.security",
        "prefix/services/vendor.security tail/services/vendor.security",
        "prefix\n/services/vendor.security\n界/services/vendor.security",
        "/services/vendorXsecurity",
    ] {
        assert_reference_count(&LazyWrappedLiteral, pattern, text);
        assert_reference_count(&LazyWrappedRecord, LazyWrappedRecord.as_str(), text);
        assert_eq!(
            LazyWrappedLiteral.find(text).map(|matched| matched.range()),
            reference.find(text).map(|matched| matched.range()),
            "{text:?}",
        );
    }
    for text in ["", "ax", "xyaxzzay", "xayzax", "界axay", "ayzzzaxay"] {
        assert_reference_count(
            &LazyWrappedAlternatives,
            LazyWrappedAlternatives.as_str(),
            text,
        );
    }
    for text in ["", "xxab", "xxabxxab", "xxx", "xaxb"] {
        assert_reference_count(&BranchLocalLazyPrefix, BranchLocalLazyPrefix.as_str(), text);
    }
    for length in [64, 255, 256, 257, 4_096] {
        assert_reference_count(
            &LazyWrappedLiteral,
            pattern,
            &format!("{} /services/vendor.security", "x".repeat(length)),
        );
    }
}

#[test]
fn nested_literal_prefixes_preserve_boundaries_fields_and_search_offsets() {
    let pattern = NestedLiteralPrefix.as_str();
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for text in [
        "",
        pattern,
        "pack:a near ",
        "bundle:界 near pack:é near ",
        "pack bundle:empty pack:a near ",
        "xpack:a near bundle:b near ",
        "pack: near bundle:b near ",
        "pack:\u{2003} near bundle:b near ",
    ] {
        assert_reference_count(&NestedLiteralPrefix, pattern, text);
        for from in text
            .char_indices()
            .map(|(from, _)| from)
            .chain(iter::once(text.len()))
        {
            assert_eq!(
                NestedLiteralPrefix
                    .find_at(text, from)
                    .map(|matched| matched.range()),
                reference.find_at(text, from).map(|matched| matched.range()),
                "{text:?} {from}",
            );
        }
    }
    for length in [0, 200, 255, 256, 257, 4_096] {
        assert_reference_count(
            &NestedLiteralPrefix,
            pattern,
            &format!("{} bundle:界 near ", "pack+".repeat(length)),
        );
    }
}

#[test]
fn auxiliary_literal_context_preserves_the_original_required_literal() {
    let notice = AuxiliaryNoticeContext.as_str();
    let reference =
        regex::Regex::new(notice).expect("test fixture must compile or produce the expected match");
    for text in [
        "",
        notice,
        "// Author (C) 123 extra permission is granted extra END OF TERMS.",
        "//\u{2003}Author (C) ١٢٣ extra permission is granted extra END OF TERMS.",
        "// Author (C) 123 extra permission denied extra END OF TERMS.",
        "//Author (C) 123 extra permission is granted extra END OF TERMS.",
        "// bad permission is granted // Author (C) 123 extra permission is granted extra END OF TERMS.",
    ] {
        assert_reference_count(&AuxiliaryNoticeContext, notice, text);
        for from in text
            .char_indices()
            .map(|(from, _)| from)
            .chain(iter::once(text.len()))
        {
            assert_eq!(
                AuxiliaryNoticeContext
                    .find_at(text, from)
                    .map(|matched| matched.range()),
                reference.find_at(text, from).map(|matched| matched.range()),
                "{text:?} {from}",
            );
        }
    }
    let quoted = AuxiliaryQuotedContext.as_str();
    for text in [
        "",
        quoted,
        "DEFINE KEY \"entry\"",
        "DEFINE UNIQUE KEY\u{2003}\"界\" RESTRICTION \"x\"",
        "RESTRICTION \"\"",
        "DEFINE KEY\"entry\"",
        "\"first\" prefix \"second\" DEFINE KEY \"entry\"",
    ] {
        assert_reference_count(&AuxiliaryQuotedContext, quoted, text);
    }
}

#[test]
fn mandatory_literal_context_preserves_repetition_unicode_and_later_candidates() {
    let numeric = ContextualNumericRecord.as_str();
    for text in [
        "",
        numeric,
        "reva 123 Api-tail",
        "revb.１２_Apitail",
        "revb.１２_144x_Api-tail",
        "reva ١٢٣ Apitail revb_42_Api-tail",
        "rev[ab] 123 Api-tail reva 123 Apitail",
        "reva + Apitail",
        "revb 123x Apitail",
    ] {
        assert_reference_count(&ContextualNumericRecord, numeric, text);
    }
    let unicode = ContextualUnicodeRun.as_str();
    let reference = regex::Regex::new(unicode)
        .expect("test fixture must compile or produce the expected match");
    for text in [
        "",
        unicode,
        " Ж)",
        " ЖЖ)",
        " ЖЖ) Ж]",
        "\u{2003}ЖЖ]",
        "界ЖЖ)",
        "Ж)",
        " ЖЖ+)",
    ] {
        assert_reference_count(&ContextualUnicodeRun, unicode, text);
        for from in text
            .char_indices()
            .map(|(from, _)| from)
            .chain(iter::once(text.len()))
        {
            assert_eq!(
                ContextualUnicodeRun
                    .find_at(text, from)
                    .map(|matched| matched.range()),
                reference.find_at(text, from).map(|matched| matched.range()),
                "{text:?} {from}",
            );
        }
    }
    for length in [200, 255, 256, 257] {
        assert_reference_count(
            &ContextualUnicodeRun,
            unicode,
            &format!("{} ЖЖ)", "x".repeat(length)),
        );
    }
}

#[test]
fn mandatory_delimited_fields_preserve_unicode_and_short_input_bounds() {
    let path = r"(.*?)/services/vendor.product/containers/(?<name>[^/]+)/records/(?<record>[^/]+)";
    for text in [
        "",
        path,
        "/services/vendor.product/containers/a/records/b",
        "/services/vendorXproduct/containers/界/records/é",
        "/services/vendor.product/containers//records/b",
        "/services/vendor.product/containers/a/x/records/b",
        "product/containers/a/records/b",
        "/services/vendor.product/containers/a/records/b /services/vendor.product/containers/c/records/d",
        "/services/vendor.product/containers/[^/]+)/records/b",
        "/records/x/services/vendor.product/containers/a/records/b",
    ] {
        assert_reference_count(&DelimitedPath, path, text);
    }
    for length in [0, 64, 200, 255, 256, 257, 4_096] {
        assert_reference_count(
            &DelimitedPath,
            path,
            &format!(
                "{}/services/vendor.product/containers/界/records/final",
                "x".repeat(length)
            ),
        );
    }
    assert_reference_count(
        &DelimitedPath,
        path,
        &format!(
            "{}/services/vendor.product/containers/界/records/final",
            "/records/x".repeat(12)
        ),
    );
    let record = r"start-marker;(?<field>[^;]+);completion-marker";
    for text in [
        "",
        record,
        "start-marker;x;completion-marker",
        "start-marker;界é;completion-marker",
        "start-marker;;completion-marker",
        "start-marker;x;y;completion-marker",
        "start-marker;x;completion-markerstart-marker;y;completion-marker",
    ] {
        assert_reference_count(&DelimitedRecord, record, text);
    }
}

const OPTIONAL_SPACES: FixedFieldPiece = FixedFieldPiece::Run {
    ascii_mask: 1 << b' ',
    ascii_only: true,
    min: 0,
    max: 2,
    predicate: |ch| ch == ' ',
};
const UPPERCASE_FIELD: FixedFieldPiece = FixedFieldPiece::Run {
    ascii_mask: ((1 << 26) - 1) << b'A',
    ascii_only: true,
    min: 1,
    max: 4,
    predicate: |ch| ch.is_ascii_uppercase(),
};

static HP_BUILD: &[FixedFieldPiece] = &[
    FixedFieldPiece::Literal(b";"),
    OPTIONAL_SPACES,
    FixedFieldPiece::Literal(b"HP "),
    UPPERCASE_FIELD,
    FixedFieldPiece::Literal(b" Build"),
];
static HP_END: &[FixedFieldPiece] = &[
    FixedFieldPiece::Literal(b";"),
    OPTIONAL_SPACES,
    FixedFieldPiece::Literal(b"HP "),
    UPPERCASE_FIELD,
    FixedFieldPiece::Literal(b") End"),
];
static ZX_DONE: &[FixedFieldPiece] = &[
    FixedFieldPiece::Literal(b";"),
    OPTIONAL_SPACES,
    FixedFieldPiece::Literal(b"ZX "),
    UPPERCASE_FIELD,
    FixedFieldPiece::Literal(b" Done"),
];
static CLASS_ONLY: &[FixedFieldPiece] = &[FixedFieldPiece::Literal(b";"), UPPERCASE_FIELD];

#[expect(
    clippy::too_many_lines,
    reason = "the test keeps its table fixture and all dependent assertions together"
)]
#[test]
fn fixed_field_backtracking_preserves_overlapping_and_unicode_suffixes() {
    const UNICODE_FIELD: FixedFieldPiece = FixedFieldPiece::Run {
        ascii_mask: ((1 << 26) - 1) << b'A',
        ascii_only: false,
        min: 1,
        max: 4,
        predicate: |ch| ch.is_ascii_uppercase() || ch == '\u{e9}',
    };
    static DISJOINT: &[FixedFieldPiece] = &[
        FixedFieldPiece::Literal(b";"),
        UPPERCASE_FIELD,
        FixedFieldPiece::Literal(b" Build"),
    ];
    static OVERLAP: &[FixedFieldPiece] = &[
        FixedFieldPiece::Literal(b";"),
        UPPERCASE_FIELD,
        FixedFieldPiece::Literal(b"AB"),
    ];
    static EMPTY_LITERAL: &[FixedFieldPiece] = &[
        FixedFieldPiece::Literal(b";"),
        UPPERCASE_FIELD,
        FixedFieldPiece::Literal(b""),
        FixedFieldPiece::Literal(b"AB"),
    ];
    static UNICODE: &[FixedFieldPiece] = &[
        FixedFieldPiece::Literal(b";"),
        UNICODE_FIELD,
        FixedFieldPiece::Literal(b" Build"),
    ];
    static HIGH_SUFFIX: &[FixedFieldPiece] = &[
        FixedFieldPiece::Literal(b";"),
        UNICODE_FIELD,
        FixedFieldPiece::Literal(b"\xc3\xa9"),
    ];
    static TWO_RUNS: &[FixedFieldPiece] = &[
        FixedFieldPiece::Literal(b";"),
        UPPERCASE_FIELD,
        UPPERCASE_FIELD,
        FixedFieldPiece::Literal(b"Z"),
    ];
    static NARROW: &[FixedFieldPiece] = &[
        FixedFieldPiece::Literal(b";"),
        FixedFieldPiece::Run {
            ascii_mask: (1 << b'A') | (1 << b'B'),
            ascii_only: true,
            min: 1,
            max: 4,
            predicate: |ch| matches!(ch, 'A' | 'B'),
        },
        FixedFieldPiece::Literal(b" Build"),
    ];
    static NULLABLE: &[FixedFieldPiece] = &[
        FixedFieldPiece::Literal(b";"),
        FixedFieldPiece::Run {
            ascii_mask: ((1 << 25) - 1) << b'A',
            ascii_only: true,
            min: 0,
            max: 4,
            predicate: |ch| matches!(ch, 'A'..='Y'),
        },
        FixedFieldPiece::Literal(b"Z"),
    ];
    static ANY_ASCII: &[FixedFieldPiece] = &[
        FixedFieldPiece::Literal(b";"),
        FixedFieldPiece::Run {
            ascii_mask: u128::MAX,
            ascii_only: true,
            min: 1,
            max: 4,
            predicate: |ch| ch.is_ascii(),
        },
        FixedFieldPiece::Literal(b" Build"),
    ];
    static WIDE_ASCII: &[FixedFieldPiece] = &[
        FixedFieldPiece::Literal(b";"),
        FixedFieldPiece::Run {
            ascii_mask: u128::MAX,
            ascii_only: true,
            min: 2,
            max: 20,
            predicate: |ch| ch.is_ascii(),
        },
        FixedFieldPiece::Literal(b"AB"),
    ];
    static ASCII_OR_ACCENT: &[FixedFieldPiece] = &[
        FixedFieldPiece::Literal(b";"),
        FixedFieldPiece::Run {
            ascii_mask: u128::MAX,
            ascii_only: false,
            min: 1,
            max: 12,
            predicate: |ch| ch.is_ascii() || ch == '\u{e9}',
        },
        FixedFieldPiece::Literal(b"\xc3\xa9"),
    ];
    for (pieces, pattern, sample) in [
        (DISJOINT, r";[A-Z]{1,4} Build", ";AAAA Build"),
        (OVERLAP, r";[A-Z]{1,4}AB", ";AAAAB"),
        (EMPTY_LITERAL, r";[A-Z]{1,4}(?:)AB", ";AAAAB"),
        (UNICODE, r";[A-Zé]{1,4} Build", ";Aé Build"),
        (HIGH_SUFFIX, r";[A-Zé]{1,4}é", ";Aé"),
        (TWO_RUNS, r";[A-Z]{1,4}[A-Z]{1,4}Z", ";ABZ"),
        (NARROW, r";[AB]{1,4} Build", ";ABAB Build"),
        (NULLABLE, r";[A-Y]{0,4}Z", ";Z"),
        (ANY_ASCII, r";[\x00-\x7f]{1,4} Build", "; Ab Build"),
        (WIDE_ASCII, r";[\x00-\x7f]{2,20}AB", ";xxAB"),
        (ASCII_OR_ACCENT, r";[\x00-\x7fé]{1,12}é", ";aé"),
    ] {
        let branches = [FixedFieldBranch {
            pieces,
            anchor_piece: 0,
        }];
        let reference = regex::bytes::Regex::new(pattern)
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(reference.find_iter(sample.as_bytes()).count(), 1);
        for bytes in [
            b";;;".to_vec(),
            b";AAAAA Build;AAAA Build".to_vec(),
            b";AAAAAB;AAAAB".to_vec(),
            ";ééééé Build;ééé Build".as_bytes().to_vec(),
            b"\xff;;;;;AAAA Build\x80;AAAAB".to_vec(),
            b"; Bu".to_vec(),
            b";abcdefghijklmnopqrstuvwxyzAB;abcdefghABAB Build;x\xc3\xa9".to_vec(),
            ";aaaaaaaaaéaaaaéaaaaaaaaaaaaaaaaaaaaéé;ab\nAB"
                .as_bytes()
                .to_vec(),
            [b";;;;".as_slice(), sample.as_bytes(), b";;;;;"].concat(),
            [
                b";".repeat(4096),
                sample.as_bytes().to_vec(),
                b";".repeat(4096),
            ]
            .concat(),
        ] {
            assert_eq!(
                count_fixed_opener_field_sequences(&bytes, b";", &branches, &OnceLock::new()),
                reference.find_iter(&bytes).count(),
                "{pattern} on {bytes:?}"
            );
            assert_eq!(
                count_fixed_field_sequence(&bytes, b";", &pieces[1..], &OnceLock::new()),
                reference.find_iter(&bytes).count(),
                "{pattern} on {bytes:?}"
            );
        }
    }
}

#[test]
fn shared_opener_required_guard_preserves_failed_and_later_accepted_branches() {
    for (pieces, pattern, haystacks) in [
        (
            [HP_BUILD, HP_END],
            r"; {0,2}HP ([A-Z]{1,4})(?: Build|\) End)",
            &[
                b"".as_slice(),
                b";;;~~~~;;;",
                b";;;; HP A Build;  HP B) End",
                b"; HP A Build;;;;",
                b"; HP / Build;;;;",
                b"; HP A Build; HP / Build;;;;",
                b"\xff;;;;;HP A Build\x80;;; HP B) End",
                b";\xff;;;; HP A Build",
            ][..],
        ),
        (
            [HP_BUILD, ZX_DONE],
            r"; {0,2}(?:HP ([A-Z]{1,4}) Build|ZX ([A-Z]{1,4}) Done)",
            &[
                b";;;~~~~;;;".as_slice(),
                b";;;;; ZX A Done",
                b"; HP / Build;;;; ZX A Done",
                b";ZX A Done;HP B Build",
            ][..],
        ),
        (
            [HP_BUILD, CLASS_ONLY],
            r"; {0,2}HP ([A-Z]{1,4}) Build|;[A-Z]{1,4}",
            &[b";;;~~~~;;;".as_slice(), b";;;;;A", b";A;; HP B Build;;;C"][..],
        ),
    ] {
        let branches = pieces.map(|pieces| FixedFieldBranch {
            pieces,
            anchor_piece: 0,
        });
        let reference = regex::bytes::Regex::new(pattern)
            .expect("test fixture must compile or produce the expected match");
        for &bytes in haystacks {
            assert_eq!(
                count_fixed_opener_field_sequences(bytes, b";", &branches, &OnceLock::new()),
                reference.find_iter(bytes).count(),
                "{pattern} on {bytes:?}"
            );
        }
    }
}

regex!(
    ColonIdentifier,
    r":([A-Za-z][A-Za-z0-9_]*)|\*",
    dialect = Rust
);
regex!(
    Options,
    r"(\$[-a-zA-Z0-9_]+|--[-a-zA-Z0-9_]+)",
    dialect = Rust
);
regex!(
    Jwt,
    r"eyJ[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}",
    dialect = Python
);
regex!(Version, r"-[0-9]+-g[0-9a-f]{7,}", dialect = Go);
regex!(
    OutsideDiff,
    r"<summary>⚠️ Outside diff range comments \(\d+\)</summary>",
    dialect = Python
);
regex!(
    Nitpick,
    r"<summary>🧹 Nitpick comments \(\d+\)</summary>",
    dialect = Python
);
regex!(DollarDigits, r"\$\d+\$", dialect = Go);
regex!(CssClass, r"\.([A-Za-z_][A-Za-z0-9_-]*)", dialect = Go);
regex!(
    SphinxRole,
    r":([A-Za-z0-9_:.+-]+):`([^`]+)`",
    dialect = Rust
);
regex!(FileContext, r"//\s*FILE-CONTEXT", dialect = Rust);
regex!(FromLiteral, r"--from-literal=([^=]+)=(\S+)", dialect = Go);
regex!(
    WakapiProvider,
    r"WAKAPI_OIDC_PROVIDERS_(\d+)_([A-Z_]+)",
    dialect = Go
);
regex!(
    GitlabToken,
    r"glcbt-[0-9a-zA-Z]{1,5}_[0-9a-zA-Z_-]{20}",
    dialect = Go
);
regex!(TimeRecord, r"Time:\s+(\d{4}-\d{2}-\d{2}\S+)", dialect = Go);
regex!(
    PartUuid,
    r"PARTUUID=([0-9A-Fa-f]{8}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{12})",
    dialect = Python
);
regex!(
    StepReference,
    r"\$\{steps\.([a-zA-Z0-9_-]+)\.([a-zA-Z0-9_]+)\}",
    dialect = Go
);
regex!(
    InfoRecord,
    r"INFO\s+(\d{2})-(\d{2})\s+(\d{2}:\d{2}:\d{2})",
    dialect = Python
);
regex!(MaliGpu, r"mali[-_]([a-z]\d+)", dialect = Go);
regex!(
    SlackRelease,
    r"notify slack channel (?P<channel>[A-Z0-9]+) about the latest release in (?P<owner>[A-Za-z0-9_.-]+)/(?P<repo>[A-Za-z0-9_.-]+) with marker (?P<marker>\S+)",
    dialect = Python
);
regex!(
    ReadIssue,
    r"read github issue (?P<owner>[A-Za-z0-9_.-]+)/(?P<repo>[A-Za-z0-9_.-]+)#(?P<num>\d+)",
    dialect = Python
);
regex!(
    CreateIssue,
    r"create a github issue in (?P<owner>[A-Za-z0-9_.-]+)/(?P<repo>[A-Za-z0-9_.-]+) titled",
    dialect = Python
);
regex!(
    CustomerTool,
    r"call\s+the\s+\w+\s+tool\s+with\s+customer_id\s*=",
    dialect = Python
);
regex!(
    SpecsRecord,
    r"Ran (?P<runCount>[\d]+) of (?P<testCount>[\d]+) Specs? in [\d]+\.[\d]+ seconds",
    dialect = Go
);
regex!(
    StoredPages,
    r"Pages\s+stored\s+in\s+compressor:\s*(\d+)\.",
    dialect = Go
);
regex!(
    FileBackedPages,
    r"File-backed\s+pages:\s*(\d+)\.",
    dialect = Go
);
regex!(
    ConstHookStore,
    r"const\s+\w+\s*=\s*(use\w+Store)\s*\(",
    dialect = Rust
);
regex!(
    ConstHook,
    r"const\s+[^=]+=\s*(use[A-Z]\w+)\s*\(",
    dialect = Rust
);
regex!(
    CapturedConstHookStore,
    r"const\s+(\w+)\s*=\s*(use\w+Store)\s*\(",
    dialect = Rust
);
regex!(
    SystemMemory,
    r#""In use system memory"\s*=\s*(\d+)"#,
    dialect = Go
);
regex!(VramBytes, r#""vramUsedBytes"\s*=\s*(\d+)"#, dialect = Go);
regex!(
    VidMemory,
    r#""In use vid memory"\s*=\s*(\d+)"#,
    dialect = Go
);
regex!(SwitchPipe, r"switch[^\n]*[^|]\|[^|]\s*\w", dialect = Go);
regex!(OnHandler, r"on:?[\w-]+\s*=\s*\{\s*(\w+)", dialect = Go);
regex!(PragmaKey, r"PRAGMA\s*key\s*=", dialect = Python);
regex!(SendRecord, r"send\s*\[\s*(\S+)\s+(\d+)\s*\]", dialect = Go);
regex!(
    TimeInAssignment,
    r#"TimeIn\s*=\s*"([^"]*)""#,
    dialect = Rust
);
regex!(
    TimeOutAssignment,
    r#"TimeOut\s*=\s*"([^"]*)""#,
    dialect = Rust
);
regex!(ScopeAssignment, r#"scope\s*=\s*"([^"]*)""#, dialect = Rust);
regex!(
    HrefAssignment,
    r#"href\s*=\s*['"]?([^'"> ]+)"#,
    dialect = Python
);
regex!(ToolAssignment, r#"tool\s*=>\s*"([^"]+)""#, dialect = Rust);
regex!(PathAssignment, r#"path\s*:\s*\"([^\"]+)\""#, dialect = Rust);
regex!(
    DofileCall,
    r#"dofile\s*\(\s*['"]([^'"]+)['"]\s*\)"#,
    dialect = Python
);
regex!(
    RequireCall,
    r#"require\s*\(\s*['"]([^'"]+)['"]\s*\)"#,
    dialect = Python
);
regex!(SourceAssignment, r"source\s*=\s*(\S+)", dialect = Go);
regex!(Return200, r"return\s+200", dialect = Rust);
regex!(
    BasePathAssignment,
    r#"basePath\s*\+\s*["']([^"']+)["']"#,
    dialect = Rust
);
regex!(
    LogoFileAssignment,
    r#"logoFile\s*=\s*(?:"|')([^"']+)(?:"|')"#,
    dialect = Rust
);

fn assert_parity<R: Regex>(regex: &R, pattern: &'static str, haystack: &str) {
    static COLON: OnceLock<regex::Regex> = OnceLock::new();
    static OPTIONS: OnceLock<regex::Regex> = OnceLock::new();
    static JWT: OnceLock<regex::Regex> = OnceLock::new();
    static VERSION: OnceLock<regex::Regex> = OnceLock::new();
    let reference = match pattern {
        r":([A-Za-z][A-Za-z0-9_]*)|\*" => COLON.get_or_init(|| {
            regex::Regex::new(pattern)
                .expect("test fixture must compile or produce the expected match")
        }),
        r"(\$[-a-zA-Z0-9_]+|--[-a-zA-Z0-9_]+)" => OPTIONS.get_or_init(|| {
            regex::Regex::new(pattern)
                .expect("test fixture must compile or produce the expected match")
        }),

        r"eyJ[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}" => JWT.get_or_init(|| {
            regex::Regex::new(pattern)
                .expect("test fixture must compile or produce the expected match")
        }),
        _ => VERSION.get_or_init(|| {
            regex::Regex::new(pattern)
                .expect("test fixture must compile or produce the expected match")
        }),
    };
    assert_eq!(
        regex.count(haystack),
        reference.find_iter(haystack).count(),
        "{pattern} on {haystack:?}"
    );
}

fn assert_reference_count(regex: &impl Regex<str>, pattern: &str, haystack: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        regex.count(haystack),
        reference.find_iter(haystack).count(),
        "{pattern:?} on {haystack:?}"
    );
}

#[test]
fn all_forms_bounds_and_adjacent_matches_are_exact() {
    const COLON: &str = r":([A-Za-z][A-Za-z0-9_]*)|\*";
    const OPTIONS: &str = r"(\$[-a-zA-Z0-9_]+|--[-a-zA-Z0-9_]+)";
    const JWT: &str = r"eyJ[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}";
    const VERSION: &str = r"-[0-9]+-g[0-9a-f]{7,}";

    for haystack in [
        "", ":a", ":Name_1", ":9bad", ":", "*", "**", ":a:b", ":a*:b",
    ] {
        assert_parity(&ColonIdentifier, COLON, haystack);
    }
    for haystack in [
        "$a",
        "$-A_9",
        "$",
        "--flag",
        "---",
        "--a--b",
        "$a--b",
        "x--flag$next",
    ] {
        assert_parity(&Options, OPTIONS, haystack);
    }
    let field20 = "a".repeat(20);
    for haystack in [
        format!("eyJ{field20}.{field20}.{field20}"),
        format!("eyJ{}.{field20}.{field20}", "a".repeat(19)),
        format!("eyJ{field20}.{}.{field20}", "b".repeat(19)),
        format!("eyJ{field20}.{field20}.{}", "c".repeat(19)),
        format!("eyJ{field20}.{field20}.{field20}eyJ{field20}.{field20}.{field20}"),
    ] {
        assert_parity(&Jwt, JWT, &haystack);
    }
    for haystack in [
        "-1-g0123456",
        "-123-gdeadbee",
        "-0-gabcdef0-2-g1234567",
        "-g1234567",
        "-1-g123456",
        "-١-g1234567",
    ] {
        assert_parity(&Version, VERSION, haystack);
    }
}

#[test]
fn malformed_dense_candidates_and_prose_match_reference() {
    let cases = [
        ":9".repeat(64 * 1024),
        "-- ".repeat(64 * 1024),
        "eyJshort.short.short ".repeat(32 * 1024),
        "-x-gzzzzzzz ".repeat(32 * 1024),
        "ordinary Unicode prose 世界 ".repeat(32 * 1024),
    ];
    for haystack in &cases {
        assert_parity(&ColonIdentifier, r":([A-Za-z][A-Za-z0-9_]*)|\*", haystack);
        assert_parity(&Options, r"(\$[-a-zA-Z0-9_]+|--[-a-zA-Z0-9_]+)", haystack);
        assert_parity(
            &Jwt,
            r"eyJ[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}",
            haystack,
        );
        assert_parity(&Version, r"-[0-9]+-g[0-9a-f]{7,}", haystack);
    }
    let alternating = "-0-0-0-g0-g000000 ".repeat(32 * 1024);
    assert_parity(&Version, r"-[0-9]+-g[0-9a-f]{7,}", &alternating);
}

#[test]
fn randomized_candidate_streams_match_reference() {
    let alphabet = [
        ":a", ":9", "*", "$x", "--y", "eyJ", ".abc", "-1-g", "deadbee", " ", "世界",
    ];
    let mut state = 0x510e_527fu32;
    for _ in 0..512 {
        let mut haystack = String::new();
        for _ in 0..16 {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            haystack.push_str(alphabet[(state as usize) % alphabet.len()]);
        }
        assert_parity(&ColonIdentifier, r":([A-Za-z][A-Za-z0-9_]*)|\*", &haystack);
        assert_parity(&Options, r"(\$[-a-zA-Z0-9_]+|--[-a-zA-Z0-9_]+)", &haystack);
        assert_parity(
            &Jwt,
            r"eyJ[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}",
            &haystack,
        );
        assert_parity(&Version, r"-[0-9]+-g[0-9a-f]{7,}", &haystack);
    }
}

#[test]
fn captures_remain_generic() {
    assert_eq!(
        ColonIdentifier
            .captures(":Name_1")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("Name_1")
    );
    assert_eq!(
        Options
            .captures("--flag")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("--flag")
    );
}

fn assert_count_matches_find<R: Regex>(regex: &R, haystack: &str) {
    assert_eq!(regex.count(haystack), regex.find_iter(haystack).count());
}

#[test]
fn unicode_literals_runs_closers_and_whitespace_match_find() {
    for haystack in [
        "<summary>⚠️ Outside diff range comments (12)</summary>",
        "<summary>⚠️ Outside diff range comments (１２)</summary>",
        "<summary>⚠️ Outside diff range comments ()</summary>",
        "<summary>🧹 Nitpick comments (7)</summary><summary>🧹 Nitpick comments (8)</summary>",
    ] {
        assert_count_matches_find(&OutsideDiff, haystack);
        assert_count_matches_find(&Nitpick, haystack);
    }
    for haystack in ["$1$", "$123$$45$", "$١$", "$$", "$12"] {
        assert_count_matches_find(&DollarDigits, haystack);
    }
    for haystack in [".name", "._private-1", ".9bad", "..valid", ".é"] {
        assert_count_matches_find(&CssClass, haystack);
    }
    for haystack in [
        ":role:`body`",
        ":domain:role:`Unicode 世界`",
        ":a::`body`",
        ":bad:`unterminated",
        ":x:`one`:y:`two`",
    ] {
        assert_count_matches_find(&SphinxRole, haystack);
    }
    for haystack in [
        "//FILE-CONTEXT",
        "// \tFILE-CONTEXT",
        "//\u{2003}FILE-CONTEXT",
        "//\nFILE-CONTEXT",
        "/ FILE-CONTEXT",
    ] {
        assert_count_matches_find(&FileContext, haystack);
    }
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "capture parity across the specialized opener families is one regression matrix"
)]
fn fixed_opener_target_captures_remain_generic() {
    assert_eq!(
        CssClass
            .captures(".component-name")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("component-name")
    );
    let captures = SphinxRole
        .captures(":domain:role:`body text`")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "domain:role"
    );
    assert_eq!(
        captures
            .get(2)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "body text"
    );
    let captures = WakapiProvider
        .captures("WAKAPI_OIDC_PROVIDERS_12_GOOGLE_")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "12"
    );
    assert_eq!(
        captures
            .get(2)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "GOOGLE_"
    );
    let captures = StepReference
        .captures("${steps.build.output_2}")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "build"
    );
    assert_eq!(
        captures
            .get(2)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "output_2"
    );
    let captures = InfoRecord
        .captures("INFO 08-31 04:05:59")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "08"
    );
    assert_eq!(
        captures
            .get(2)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "31"
    );
    assert_eq!(
        captures
            .get(3)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "04:05:59"
    );
    let captures = SlackRelease
        .captures(
            "notify slack channel RELEASES about the latest release in owner/repo with marker v1",
        )
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures
            .name("channel")
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "RELEASES"
    );
    assert_eq!(
        captures
            .name("owner")
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "owner"
    );
    assert_eq!(
        captures
            .name("repo")
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "repo"
    );
    assert_eq!(
        captures
            .name("marker")
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "v1"
    );
    let captures = ReadIssue
        .captures("read github issue owner/repo#１２")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures
            .name("owner")
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "owner"
    );
    assert_eq!(
        captures
            .name("repo")
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "repo"
    );
    assert_eq!(
        captures
            .name("num")
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "１２"
    );
}

#[test]
fn internal_anchor_candidates_do_not_hide_an_earlier_match_start() {
    const PATTERN: &str = r"--from-literal=([^=]+)=(\S+)";
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    for haystack in [
        PATTERN,
        "--from-literal=name=value",
        "--from-literal=a=b--from-literal=c=d",
        "prefix --from-literal=(x=y",
        "--from-literal=abc",
        "--from-literal==value",
        "--from-literal=name=",
        "=--from-literal=abc",
        "--from-literal=a b=c",
    ] {
        assert_eq!(
            FromLiteral.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}

fn assert_field_sequence_parity<R: Regex>(regex: &R, haystack: &str) {
    assert_eq!(
        regex.count(haystack),
        regex.find_iter(haystack).count(),
        "{haystack:?}"
    );
}

regex!(
    SuffixAnchoredOpeners,
    r"(?s)(<Q:(entry|root)>)<Q:item>/?([^<]*)/?</Q:item>",
    dialect = Rust
);

#[test]
fn suffix_anchored_opener_guard_preserves_later_and_long_records() {
    let reference = regex::Regex::new(SuffixAnchoredOpeners.as_str())
        .expect("test fixture must compile or produce the expected match");
    for text in [
        SuffixAnchoredOpeners.as_str().to_owned(),
        "</Q:item><Q:entry><Q:item>one</Q:item>".to_owned(),
        "<Q:root><Q:item>/é/</Q:item><Q:entry><Q:item>two</Q:item>".to_owned(),
        format!("{}<Q:root><Q:item>value</Q:item>", "</Q:item>".repeat(40)),
        format!("<Q:entry><Q:item>{}</Q:item>", "évalue".repeat(50)),
    ] {
        assert_eq!(
            SuffixAnchoredOpeners.count(&text),
            reference.find_iter(&text).count(),
            "{text:?}"
        );
    }
}

regex!(
    IdeosRecord,
    r"; {0,2}(?:Ideos |IDEOS )([^;/]{1,50}\s{0,5}|\s{0,5})Build",
    dialect = Rust
);
regex!(
    AsciiIdeosRecord,
    r"; {0,2}(?:Ideos |IDEOS )([A-Za-z0-9 _.-]{1,50}[ \t]{0,5}|[ \t]{0,5})Build",
    dialect = Rust
);
regex!(SuffixRetry, r";A[abBD]{2,4}(?:B|CE)D", dialect = Rust);
regex!(
    SharedFirstByte,
    r"(?:;A|;B)[ab]{1,4}(?:END|DONED)",
    dialect = Rust
);
regex!(
    DifferentFirstByte,
    r"(?:;A|:B)[ab]{1,4}(?:END|DONED)",
    dialect = Rust
);
regex!(UnicodeOpener, r"é[ab]{1,50}(?:END|DONED)", dialect = Rust);
regex!(
    PartialSharedOpener,
    r"(?:;AA|;BC)[ab]{1,4}(?:END|DONED)",
    dialect = Rust
);
regex!(UnboundedSuffixRetry, r";A[abBD]+(?:B|CE)D", dialect = Rust);
regex!(
    BoundedBranchPriority,
    r";([abEND]{1,3}|[abEND]{1,6})END",
    dialect = Rust
);
regex!(
    UnicodeLongOpener,
    r"é界[ab]{1,50}(?:END|DONED)",
    dialect = Rust
);

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
pub(crate) fn suffix_opener_string_screens() -> usize {
    fn check<R: Regex>(matcher: R, samples: &[String]) -> usize {
        let reference = regex::Regex::new(matcher.as_str())
            .expect("test fixture must compile or produce the expected match");
        for text in samples {
            let expected: Vec<_> = reference
                .find_iter(text)
                .map(|m| (m.start(), m.end()))
                .collect();
            assert_eq!(matcher.count(text), expected.len(), "{text:?}");
            assert_eq!(matcher.is_match(text), !expected.is_empty(), "{text:?}");
            let actual: Vec<_> = matcher
                .find_iter(text)
                .map(|m| (m.start(), m.end()))
                .collect();
            assert_eq!(actual, expected, "{text:?}");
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
            assert_eq!(actual, expected, "{text:?}");
        }
        samples.len()
    }

    let alphabet = [
        ";", " ", "Ideos ", "IDEOS ", "a", "Build", "é", "/", "\u{2003}",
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
        ";ABDBBD",
        ";ABDBBD;AaBBD",
        ";AaEND;BbDONED",
        ":BbDONED;AaEND",
        "éaENDébDONED",
        ";AaEND;BbDONED;AAaEND;BCbDONED",
        ":BbDONED;AaEND;aENDEND",
        "éaENDébDONEDé界aENDé界bDONED",
        "Build; Ideos abcBuildBuild",
        "; Ideos abcBuild; IDEOS Build",
        "; Ideos /Build; IDEOS aBuild",
        "; IDEOS \u{2003}Build",
        ";   Ideos aBuild",
        "\0Buildé; IDEOS éBuild",
    ] {
        samples.push(text.to_owned());
    }
    for length in [0, 1, 2, 4, 5, 49, 50, 51, 55, 112, 256, 257, 1024, 4096] {
        for text in [
            "abcBuild ".repeat(length / 9 + 1),
            format!("{}; Ideos abcBuild", "!".repeat(length)),
            format!("{}; IDEOS éBuild", "é".repeat(length)),
            format!("; IDEOS {}Build", "a".repeat(length)),
            format!("; IDEOS {}Build", "é".repeat(length)),
            format!("; Ideos {}Build", " ".repeat(length)),
            "; Ideos abcBuild ".repeat(length / 17 + 1),
            format!("; Wrong {}", "abcBuild ".repeat(length / 9 + 1)),
        ] {
            samples.push(text);
        }
    }
    assert_eq!(SuffixRetry.count(";ABDBBD"), 1);
    assert_eq!(SuffixRetry.count(";ABDBBD;AaBBD"), 2);
    assert_eq!(IdeosRecord.count("Build; Ideos abcBuildBuild"), 1);
    check(IdeosRecord, &samples)
        + check(AsciiIdeosRecord, &samples)
        + check(SuffixRetry, &samples)
        + check(SharedFirstByte, &samples)
        + check(DifferentFirstByte, &samples)
        + check(UnicodeOpener, &samples)
        + check(PartialSharedOpener, &samples)
        + check(UnboundedSuffixRetry, &samples)
        + check(BoundedBranchPriority, &samples)
        + check(UnicodeLongOpener, &samples)
}

#[test]
fn suffix_anchored_opener_skip_preserves_retries_and_unicode_offsets() {
    assert_eq!(suffix_opener_string_screens(), 75_070);
}

#[test]
fn multi_field_sequences_match_generic_find() {
    for haystack in [
        "WAKAPI_OIDC_PROVIDERS_12_GOOGLE_",
        "WAKAPI_OIDC_PROVIDERS_１２_GOOGLE",
        "WAKAPI_OIDC_PROVIDERS__GOOGLE",
        "WAKAPI_OIDC_PROVIDERS_1_lower",
    ] {
        assert_field_sequence_parity(&WakapiProvider, haystack);
    }
    for haystack in [
        "glcbt-Ab9_12345678901234567890",
        "glcbt-abcdef_12345678901234567890",
        "glcbt-a_1234567890123456789",
        "glcbt-a_12345678901234567890_",
    ] {
        assert_field_sequence_parity(&GitlabToken, haystack);
    }
    for haystack in [
        "Time: 2026-08-31T04:00:00Z",
        "Time:\t２０２６-０８-３１suffix",
        "Time:2026-08-31Z",
        "Time: 2026-8-31Z",
    ] {
        assert_field_sequence_parity(&TimeRecord, haystack);
    }
    for haystack in [
        "PARTUUID=01234567-89ab-cdef-0123-456789abcdef",
        "PARTUUID=01234567-89AB-CDEF-0123-456789ABCDEF",
        "PARTUUID=01234567-89ab-cdef-0123-456789abcde",
        "PARTUUID=01234567-89ab-cdef-0123-456789abcdef0",
    ] {
        assert_field_sequence_parity(&PartUuid, haystack);
    }
    for haystack in [
        "${steps.build-one.output_2}",
        "${steps.a.b}${steps.c-d.e_f}",
        "${steps..output}",
        "${steps.build.output-2}",
    ] {
        assert_field_sequence_parity(&StepReference, haystack);
    }
    for haystack in [
        "INFO 08-31 04:05:59",
        "INFO\u{2003}０８-３１\u{2003}０４:０５:５９",
        "INFO 8-31 04:05:59",
        "INFO 08-31 04:05",
    ] {
        assert_field_sequence_parity(&InfoRecord, haystack);
    }
    for haystack in ["mali-g52", "mali_t８６０", "mali-G52", "mali-g", "malig52"] {
        assert_field_sequence_parity(&MaliGpu, haystack);
    }
}

#[test]
fn randomized_multi_field_candidate_streams_match_find() {
    let alphabet = [
        "WAKAPI_OIDC_PROVIDERS_",
        "glcbt-",
        "Time:",
        "PARTUUID=",
        "${steps.",
        "INFO",
        "mali-",
        "12",
        "１２",
        "_",
        "-",
        ":",
        " ",
        "\u{2003}",
        "abc",
        "}",
    ];
    let mut state = 0x243f_6a88u32;
    for _ in 0..256 {
        let mut haystack = String::new();
        for _ in 0..24 {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            haystack.push_str(alphabet[(state as usize) % alphabet.len()]);
        }
        assert_field_sequence_parity(&WakapiProvider, &haystack);
        assert_field_sequence_parity(&GitlabToken, &haystack);
        assert_field_sequence_parity(&TimeRecord, &haystack);
        assert_field_sequence_parity(&PartUuid, &haystack);
        assert_field_sequence_parity(&StepReference, &haystack);
        assert_field_sequence_parity(&InfoRecord, &haystack);
        assert_field_sequence_parity(&MaliGpu, &haystack);
    }
}

#[test]
fn natural_language_records_match_generic_find() {
    for haystack in [
        "notify slack channel RELEASES about the latest release in owner/repo with marker v1",
        "notify slack channel A1 about the latest release in org.name/repo-name with marker 世界",
        "notify slack channel lower about the latest release in owner/repo with marker v1",
        "notify slack channel A about the latest release in owner/repo with marker ",
    ] {
        assert_field_sequence_parity(&SlackRelease, haystack);
    }
    for haystack in [
        "read github issue owner/repo#123",
        "read github issue org.name/repo-name#１２３",
        "read github issue owner/#123",
        "read github issue owner/repo#",
    ] {
        assert_field_sequence_parity(&ReadIssue, haystack);
    }
    for haystack in [
        "create a github issue in owner/repo titled",
        "create a github issue in org.name/repo-name titled",
        "create a github issue in owner/ titled",
        "create a github issue in owner/repo title",
    ] {
        assert_field_sequence_parity(&CreateIssue, haystack);
    }
    for haystack in [
        "call the lookup tool with customer_id=",
        "call\u{2003}the\tlookup_１２\n tool with customer_id \u{2003}=",
        "call the tool with customer_id=",
        "call the lookup tool with customer_id",
    ] {
        assert_field_sequence_parity(&CustomerTool, haystack);
    }
    for haystack in [
        "Ran 12 of 13 Specs in 1.25 seconds",
        "Ran １２ of １３ Spec in １.２５ seconds",
        "Ran 12 of 13 Specss in 1.25 seconds",
        "Ran 12 of Specs in 1.25 seconds",
    ] {
        assert_field_sequence_parity(&SpecsRecord, haystack);
    }
    for haystack in [
        "Pages stored in compressor: 123.",
        "Pages\u{2003}stored\tin\ncompressor:\u{2003}１２３.",
        "Pages stored in compressor: .",
        "File-backed pages: 42.",
        "File-backed\u{2003}pages:\t４２.",
        "File-backed pages: 42",
    ] {
        assert_field_sequence_parity(&StoredPages, haystack);
        assert_field_sequence_parity(&FileBackedPages, haystack);
    }
}

#[test]
fn randomized_natural_language_record_candidates_match_find() {
    let alphabet = [
        "notify slack channel ",
        " about the latest release in ",
        " with marker ",
        "read github issue ",
        "create a github issue in ",
        " titled",
        "call",
        "the",
        "tool",
        "customer_id",
        "Ran ",
        " of ",
        " Specs in ",
        " seconds",
        "Pages",
        "stored",
        "compressor:",
        "File-backed",
        "pages:",
        "owner/repo#",
        "12",
        "１２",
        " ",
        "\u{2003}",
        "=",
        ".",
    ];
    let mut state = 0x1319_8a2eu32;
    for _ in 0..192 {
        let mut haystack = String::new();
        for _ in 0..28 {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            haystack.push_str(alphabet[(state as usize) % alphabet.len()]);
        }
        assert_field_sequence_parity(&SlackRelease, &haystack);
        assert_field_sequence_parity(&ReadIssue, &haystack);
        assert_field_sequence_parity(&CreateIssue, &haystack);
        assert_field_sequence_parity(&CustomerTool, &haystack);
        assert_field_sequence_parity(&SpecsRecord, &haystack);
        assert_field_sequence_parity(&StoredPages, &haystack);
        assert_field_sequence_parity(&FileBackedPages, &haystack);
    }
}

#[test]
fn hook_assignments_and_quoted_metrics_match_generic_find() {
    for haystack in [
        "const value = useAlphaStore(",
        "const\u{2003}名前\t=\u{2003}use状態Store (",
        "const value=useStore(",
        "const value = useAlphaStore",
        "const 9value = useAlphaStore(",
    ] {
        assert_field_sequence_parity(&ConstHookStore, haystack);
        assert_field_sequence_parity(&CapturedConstHookStore, haystack);
    }
    for haystack in [
        "const value=useThing(",
        "const arbitrary text = useURL2(",
        "const a=b=useThing(",
        "const value=uselower(",
        "const value=useThing",
    ] {
        assert_field_sequence_parity(&ConstHook, haystack);
    }
    for haystack in [
        r#""In use system memory" = 123"#,
        "\"In use system memory\"\u{2003}=\t１２３",
        r#""In use system memory" = "#,
        r#""vramUsedBytes"=456"#,
        "\"vramUsedBytes\"\u{2003}=\u{2003}４５６",
        r#""vramUsedBytes" = value"#,
        r#""In use vid memory" = 789"#,
        "\"In use vid memory\"\t=\u{2003}７８９",
        r#""In use vid memory" 789"#,
    ] {
        assert_field_sequence_parity(&SystemMemory, haystack);
        assert_field_sequence_parity(&VramBytes, haystack);
        assert_field_sequence_parity(&VidMemory, haystack);
    }

    let captures = ConstHookStore
        .captures("const value = useAlphaStore(")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "useAlphaStore"
    );
    let captures = CapturedConstHookStore
        .captures("const value = useAlphaStore(")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "value"
    );
    assert_eq!(
        captures
            .get(2)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "useAlphaStore"
    );
    assert_eq!(
        SystemMemory
            .captures(r#""In use system memory"=123"#)
            .expect("test fixture must compile or produce the expected match")
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "123"
    );
}

#[test]
fn dense_hook_and_metric_failures_match_find() {
    let const_dense = "const".repeat(1_024);
    let excluded_dense = "const     not-an-assignment ".repeat(512);
    let metric_dense = r#""In use system memory""#.repeat(512);
    let vram_dense = r#""vramUsedBytes""#.repeat(512);
    for haystack in [&const_dense, &excluded_dense, &metric_dense, &vram_dense] {
        assert_field_sequence_parity(&ConstHookStore, haystack);
        assert_field_sequence_parity(&ConstHook, haystack);
        assert_field_sequence_parity(&CapturedConstHookStore, haystack);
        assert_field_sequence_parity(&SystemMemory, haystack);
        assert_field_sequence_parity(&VramBytes, haystack);
        assert_field_sequence_parity(&VidMemory, haystack);
    }
}

#[test]
fn missing_required_literals_short_circuit_dense_openers() {
    let jwt_dense = "eyJ".repeat(1_024);
    let switch_dense = "switch".repeat(512);
    let handler_dense = "on".repeat(1_024);
    assert_parity(
        &Jwt,
        r"eyJ[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}",
        &jwt_dense,
    );
    assert_field_sequence_parity(&SwitchPipe, &switch_dense);
    assert_field_sequence_parity(&OnHandler, &handler_dense);

    for haystack in [
        "switch abc|x y",
        "switch a|b\u{2003}名",
        "switch no pipe",
        "switch a||b",
    ] {
        assert_field_sequence_parity(&SwitchPipe, haystack);
    }
    for haystack in [
        "on:event = { handler",
        "on-event=\u{2003}{\u{2003}処理",
        "onevent={handler",
        "on: = { handler",
        "on:event = handler",
    ] {
        assert_field_sequence_parity(&OnHandler, haystack);
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "the test keeps its table fixture and all dependent assertions together"
)]
#[test]
fn whitespace_and_quoted_field_records_match_reference() {
    macro_rules! parity {
        ($regex:expr, $pattern:literal, [$($haystack:expr),+ $(,)?]) => {
            $(assert_reference_count($regex, $pattern, $haystack);)+
        };
    }

    parity!(
        &PragmaKey,
        r"PRAGMA\s*key\s*=",
        [
            "PRAGMAkey=",
            "PRAGMA\u{2003}key\t=",
            "xPRAGMA key =",
            "PRAGMA value="
        ]
    );
    parity!(
        &SendRecord,
        r"send\s*\[\s*(\S+)\s+(\d+)\s*\]",
        [
            "send[topic 12]",
            "send \u{2003}[\t名前\u{2003}１２ ]",
            "send[item]",
            "send[item value]",
        ]
    );
    parity!(
        &TimeInAssignment,
        r#"TimeIn\s*=\s*"([^"]*)""#,
        [
            r#"TimeIn=""#,
            r#"TimeIn = "09:30""#,
            "TimeIn\u{2003}=\t\"値\"",
            r#"TimeIn="open"#
        ]
    );
    parity!(
        &TimeOutAssignment,
        r#"TimeOut\s*=\s*"([^"]*)""#,
        [
            r#"TimeOut="17:00""#,
            "TimeOut\u{2003}=\u{2003}\"値\"",
            r"TimeOut='17:00'"
        ]
    );
    parity!(
        &ScopeAssignment,
        r#"scope\s*=\s*"([^"]*)""#,
        [
            r#"scope="read write""#,
            r#"scope=""#,
            r#"scope="unterminated"#
        ]
    );
    parity!(
        &HrefAssignment,
        r#"href\s*=\s*['"]?([^'"> ]+)"#,
        [
            "href=target",
            "href='target",
            "href=\"target",
            "href='bad value",
            "href=>"
        ]
    );
    parity!(
        &ToolAssignment,
        r#"tool\s*=>\s*"([^"]+)""#,
        [
            r#"tool=>"hammer""#,
            "tool\u{2003}=>\t\"工具\"",
            r#"tool=>"""#
        ]
    );
    parity!(
        &PathAssignment,
        r#"path\s*:\s*\"([^\"]+)\""#,
        [r#"path:"/tmp/a""#, "path\u{2003}:\t\"路径\"", r#"path:"""#]
    );
    parity!(
        &DofileCall,
        r#"dofile\s*\(\s*['"]([^'"]+)['"]\s*\)"#,
        [
            r#"dofile("a.lua")"#,
            "dofile\u{2003}(\t'脚本.lua\"\u{2003})",
            r#"dofile("a.lua')"#
        ]
    );
    parity!(
        &RequireCall,
        r#"require\s*\(\s*['"]([^'"]+)['"]\s*\)"#,
        [
            r#"require("module")"#,
            "require\u{2003}(\t'模块\"\u{2003})",
            r"require(module)"
        ]
    );
    parity!(
        &SourceAssignment,
        r"source\s*=\s*(\S+)",
        [
            "source=value",
            "source\u{2003}=\t値",
            "source = ",
            "source=a b"
        ]
    );
    parity!(
        &Return200,
        r"return\s+200",
        ["return 200", "return\u{2003}200", "return200", "return 201"]
    );
    parity!(
        &BasePathAssignment,
        r#"basePath\s*\+\s*["']([^"']+)["']"#,
        [
            r#"basePath+"child""#,
            "basePath\u{2003}+\t'子\"",
            r#"basePath+"child'"#
        ]
    );
    parity!(
        &LogoFileAssignment,
        r#"logoFile\s*=\s*(?:"|')([^"']+)(?:"|')"#,
        [
            r#"logoFile="logo.svg""#,
            "logoFile\u{2003}=\t'徽标.svg\"",
            r#"logoFile="mixed'"#
        ]
    );

    assert_eq!(
        HrefAssignment
            .captures("href='target")
            .expect("test fixture must compile or produce the expected match")
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "target"
    );
    assert_eq!(
        LogoFileAssignment
            .captures(r#"logoFile="mixed'"#)
            .expect("test fixture must compile or produce the expected match")
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "mixed"
    );
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "the pseudo-random test sampler deliberately uses the low pointer-width bits"
)]
#[test]
fn whitespace_and_quoted_fields_handle_dense_random_candidates() {
    let mut state = 0xA24B_AED4_963E_E407u64;
    let mut haystack = String::new();
    let fragments = [
        "PRAGMA key=",
        "send[item 12]",
        r#"TimeIn="value""#,
        r#"scope="read""#,
        "href='target",
        r#"tool=>"hammer""#,
        r#"path:"/a""#,
        r#"dofile("a.lua")"#,
        r"require('module')",
        "source=value",
        "return 200",
        r#"basePath+"child""#,
        r#"logoFile="mixed'"#,
        "return return return",
        "source = ",
        "href='bad value",
    ];
    for _ in 0..512 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        haystack.push_str(fragments[state as usize % fragments.len()]);
        haystack.push(' ');
    }

    macro_rules! parity {
        ($regex:expr, $pattern:literal) => {
            assert_reference_count($regex, $pattern, &haystack);
        };
    }
    parity!(&PragmaKey, r"PRAGMA\s*key\s*=");
    parity!(&SendRecord, r"send\s*\[\s*(\S+)\s+(\d+)\s*\]");
    parity!(&TimeInAssignment, r#"TimeIn\s*=\s*"([^"]*)""#);
    parity!(&ScopeAssignment, r#"scope\s*=\s*"([^"]*)""#);
    parity!(&HrefAssignment, r#"href\s*=\s*['"]?([^'"> ]+)"#);
    parity!(&ToolAssignment, r#"tool\s*=>\s*"([^"]+)""#);
    parity!(&PathAssignment, r#"path\s*:\s*\"([^\"]+)\""#);
    parity!(&DofileCall, r#"dofile\s*\(\s*['"]([^'"]+)['"]\s*\)"#);
    parity!(&RequireCall, r#"require\s*\(\s*['"]([^'"]+)['"]\s*\)"#);
    parity!(&SourceAssignment, r"source\s*=\s*(\S+)");
    parity!(&Return200, r"return\s+200");
    parity!(&BasePathAssignment, r#"basePath\s*\+\s*["']([^"']+)["']"#);
    parity!(
        &LogoFileAssignment,
        r#"logoFile\s*=\s*(?:"|')([^"']+)(?:"|')"#
    );
}

regex!(GroupIds, r"(uid|gid|groups)=\d+\([\w\-]+\)", dialect = Rust);
regex!(
    GnupgStatus,
    r"\[GNUPG:] (GOODSIG|BADSIG|EXPSIG|EXPKEYSIG|REVKEYSIG|ERRSIG) ([0-9A-F]+) ",
    dialect = Rust
);

#[test]
fn anchor_predecessor_gate_keeps_every_admissible_candidate() {
    for haystack in [
        ")",
        "x)",
        "-)",
        "uid=1(a)",
        "uid=1(\u{e9})",
        "uid=\u{663}(a-b)",
        "-)uid=1(a-b)gid=22(\u{e9}x)",
        "groups=0(root) gid=1(\u{e9})x)",
        r"(uid|gid|groups)=\d+\([\w\-]+\)",
    ] {
        assert_reference_count(&GroupIds, r"(uid|gid|groups)=\d+\([\w\-]+\)", haystack);
    }
    for haystack in [
        " ",
        "] ",
        "[GNUPG:] GOODSIG 0A ",
        "[GNUPG:] BADSIG 0A [GNUPG:] ERRSIG FF ",
        "[GNUPG:] EXPSIG \u{e9} [GNUPG:] REVKEYSIG 1 ",
        r"\[GNUPG:] (GOODSIG|BADSIG|EXPSIG|EXPKEYSIG|REVKEYSIG|ERRSIG) ([0-9A-F]+) ",
    ] {
        assert_reference_count(
            &GnupgStatus,
            r"\[GNUPG:] (GOODSIG|BADSIG|EXPSIG|EXPKEYSIG|REVKEYSIG|ERRSIG) ([0-9A-F]+) ",
            haystack,
        );
    }
}
