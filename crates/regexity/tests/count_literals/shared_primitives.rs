#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    WebpackModules,
    r"node_modules[/\\]webpack|node_modules[/\\]css-loader",
    dialect = Rust
);
regex!(Colon, r":", dialect = Python);
regex!(Comma, r",", dialect = Python);
regex!(QuotedLine, r"(?m)^>(?:[^\n]*)", dialect = Go);
regex!(RequiredWordToken, r"\s+eq\s+'", dialect = Rust);
regex!(SuffixDigitRecord, r"q\d+zq", dialect = Rust);
regex!(SuffixWordRecord, r";\w+q;", dialect = Rust);
regex!(SuffixAlphabeticRecord, r";\p{Alpha}+q;", dialect = Rust);
regex!(SuffixUnderscoreDigitRecord, r"q_\d+_tail", dialect = Rust);
regex!(RepeatedSuffixDigitRecord, r"item_\d+__", dialect = Rust);
regex!(SpacedSuffixWordRecord, r"key \w+\.done\(\)", dialect = Rust);
regex!(
    MediumSuffixDigitRecord,
    r"cache\.items\[\d+\]_tail",
    dialect = Rust
);
regex!(
    LongSuffixClassRecord,
    r"/namespace/segment\.node/[^?/]+\?mode",
    dialect = Rust
);
regex!(CapturedWordToken, r"(\s+)(ne)(\s+);", dialect = Rust);
regex!(HeldOutFixedRun, r"[a-d0-3]{23}", dialect = Rust);
regex!(HeldOutWideFixedRun, r"[A-C0-2]{31}", dialect = Rust);
regex!(HeldOutFullFixedRun, r"[A-Z0-9]{32}", dialect = Rust);
regex!(
    ReverseAnyRequiredPrefix,
    r"emit(\/\*|\s)(?:[\s\S]+)$",
    dialect = Rust
);
regex!(
    ReverseLineRequiredPrefix,
    r"dispatch(?:/\*|\s).+$",
    dialect = Rust
);
regex!(
    RequiredPunctuationIntersection,
    r"([\p{P}&&[^:]]+\w)",
    dialect = Rust
);
regex!(
    RequiredPunctuationDifference,
    r"([\p{P}--[;:]]+\w)",
    dialect = Rust
);
regex!(RepeatedMarkerSuffix, r"q+r", dialect = Rust);
regex!(RepeatedTwoMarkerSuffix, r"[@]{2,}!", dialect = Rust);
regex!(GroupedMarkerSuffix, r"(?:q+r)+", dialect = Rust);
regex!(
    AnchoredLazyMemo,
    r"^(.*?) \[memo(?: (\d+))?\]$",
    dialect = Rust
);
regex!(AnchoredLiteralRun, r"^q*mark\d+$", dialect = Rust);
regex!(AnchoredFoldedRun, r"^(?i:x)*?mark\d+$", dialect = Rust);

#[test]
fn common_literal_suffix_counts_preserve_overlapping_witnesses() {
    regex!(CommonSuffix, r"(allowlist|blocklist)");
    regex!(RepeatedSuffix, r"(xxxaaaaa|yyyaaaaa)");
    for (ours, pattern) in [
        (
            (|text: &str| CommonSuffix.count(text)) as fn(&str) -> usize,
            CommonSuffix.as_str(),
        ),
        (
            (|text: &str| RepeatedSuffix.count(text)) as fn(&str) -> usize,
            RepeatedSuffix.as_str(),
        ),
    ] {
        let reference = regex::Regex::new(pattern)
            .expect("test fixture must compile or produce the expected match");
        for padding in [0, 255, 256, 257, 4096] {
            for tail in [
                "",
                "allowlist",
                "blocklistallowlist",
                "listallowlist",
                "allowlistblocklistallowlist",
                "xxxaaaaaa",
                "yyyaaaaa",
                "aaaaaxxxaaaaayyyaaaaa",
                "雪allowlistβblocklist",
            ] {
                for filler in ["!", "l", "a"] {
                    let haystack = format!("{}{tail}", filler.repeat(padding));
                    assert_eq!(
                        ours(&haystack),
                        reference.find_iter(&haystack).count(),
                        "{haystack:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn fixed_opener_short_rejection_preserves_later_candidates_and_unicode() {
    regex!(
        ShortOpener,
        r"@yield\s+(\S+) (iff?|when|in case of|in the case of) "
    );
    let reference = regex::Regex::new(ShortOpener.as_str())
        .expect("test fixture must compile or produce the expected match");
    let mut haystacks = vec![
        String::new(),
        ShortOpener.as_str().into(),
        "@yield".into(),
        "@yieldx".into(),
        "@yield value if ".into(),
        "@yield value when @yield other in case of ".into(),
        "@yieldx @yield value if ".into(),
        "@yield@yield value if ".into(),
        "@yieldx @yieldx @yield value in the case of ".into(),
        "@yield\u{2003}value when ".into(),
        "@yield\u{85}value if ".into(),
        "@yield雪 @yield value if ".into(),
        "prefix @yield value if ".into(),
    ];
    for len in [63, 64, 65, 255, 256, 257] {
        for prefix in ["@yieldx", "@yield value if "] {
            haystacks.push(format!("{prefix}{}", "x".repeat(len - prefix.len())));
        }
    }
    for haystack in haystacks {
        assert_eq!(
            ShortOpener.count(&haystack),
            reference.find_iter(&haystack).count(),
            "{haystack:?}"
        );
    }
}

#[test]
fn complete_numeric_field_context_preserves_later_witnesses_and_short_thresholds() {
    const PATTERN: &str = r"([^:]+):rows=([0-9]+)-([0-9]+|\*)";
    regex!(
        NumericFieldContextRust,
        r"([^:]+):rows=([0-9]+)-([0-9]+|\*)"
    );
    regex!(
        NumericFieldContextJava,
        r"([^:]+):rows=([0-9]+)-([0-9]+|\*)",
        dialect = Java
    );
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    let mut haystacks = vec![
        String::new(),
        PATTERN.into(),
        "item:rows=12-34".into(),
        "item:rows=12-*".into(),
        ":rows=1-2".into(),
        "item:rows=(0-9)".into(),
        "item:rows=0-9".into(),
        "item:rows=1x-2".into(),
        "item:rows=１２-3".into(),
        "item:rows=bad-9 later:rows=1-2".into(),
        "雪:rows=1-* tail β:rows=2-3".into(),
        "item:rows=bad-number\nnext:rows=1-2".into(),
        format!("{}:rows=(0-9){}", "x".repeat(4096), "y".repeat(4096)),
    ];
    for len in [255, 256, 257] {
        for tail in [":rows=(0-9)", ":rows=12-*"] {
            haystacks.push(format!("{}{tail}", "x".repeat(len - tail.len())));
        }
    }
    for haystack in haystacks {
        let expected = reference.find_iter(&haystack).count();
        assert_eq!(
            NumericFieldContextRust.count(&haystack),
            expected,
            "{haystack:?}"
        );
        assert_eq!(
            NumericFieldContextJava.count(&haystack),
            expected,
            "{haystack:?}"
        );
    }
}

#[test]
fn anchored_zero_run_guards_negate_the_complete_membership_expression() {
    let memo = regex::Regex::new(AnchoredLazyMemo.as_str())
        .expect("test fixture must compile or produce the expected match");
    let literal = regex::Regex::new(AnchoredLiteralRun.as_str())
        .expect("test fixture must compile or produce the expected match");
    let folded = regex::Regex::new(AnchoredFoldedRun.as_str())
        .expect("test fixture must compile or produce the expected match");
    for padding in [0, 1, 16, 63, 255, 256, 4096] {
        for suffix in [
            "",
            "mark",
            "mark7",
            "markλ",
            " [memo]",
            " [memo 2]",
            "\n [memo]",
            "λ [memo 3]",
            " [memo x]",
        ] {
            for prefix in ["q", "X", "x", "λ", "!"] {
                let text = format!("{}{suffix}", prefix.repeat(padding));
                assert_eq!(
                    AnchoredLazyMemo.count(&text),
                    memo.find_iter(&text).count(),
                    "{text:?}"
                );
                assert_eq!(
                    AnchoredLiteralRun.count(&text),
                    literal.find_iter(&text).count(),
                    "{text:?}"
                );
                assert_eq!(
                    AnchoredFoldedRun.count(&text),
                    folded.find_iter(&text).count(),
                    "{text:?}"
                );
            }
        }
    }
}

#[test]
fn short_run_suffix_counts_preserve_minimums_and_grouped_runs() {
    let repeated = regex::Regex::new(RepeatedMarkerSuffix.as_str())
        .expect("test fixture must compile or produce the expected match");
    let two = regex::Regex::new(RepeatedTwoMarkerSuffix.as_str())
        .expect("test fixture must compile or produce the expected match");
    let grouped = regex::Regex::new(GroupedMarkerSuffix.as_str())
        .expect("test fixture must compile or produce the expected match");
    for padding in [0, 1, 16, 63, 255, 256, 257, 4096] {
        for suffix in [
            "", "q", "r", "qr", "qqrr", "qqrqr", "@!", "@@!", "@@@!@@!", "λqrλ",
        ] {
            let text = format!("{}{suffix}", "!".repeat(padding));
            assert_eq!(
                RepeatedMarkerSuffix.count(&text),
                repeated.find_iter(&text).count(),
                "{text:?}"
            );
            assert_eq!(
                RepeatedTwoMarkerSuffix.count(&text),
                two.find_iter(&text).count(),
                "{text:?}"
            );
            assert_eq!(
                GroupedMarkerSuffix.count(&text),
                grouped.find_iter(&text).count(),
                "{text:?}"
            );
        }
        let text = format!("{}r{}r", "q".repeat(padding), "q".repeat(padding));
        assert_eq!(
            RepeatedMarkerSuffix.count(&text),
            repeated.find_iter(&text).count(),
            "{text:?}"
        );
        assert_eq!(
            GroupedMarkerSuffix.count(&text),
            grouped.find_iter(&text).count(),
            "{text:?}"
        );
    }
}

#[test]
fn required_set_operation_scans_preserve_ascii_and_multibyte_membership() {
    let intersection = regex::Regex::new(RequiredPunctuationIntersection.as_str())
        .expect("test fixture must compile or produce the expected match");
    let difference = regex::Regex::new(RequiredPunctuationDifference.as_str())
        .expect("test fixture must compile or produce the expected match");
    let mut suffixes = vec![
        String::new(),
        ";".to_owned(),
        ":".to_owned(),
        ",a".to_owned(),
        "—λ".to_owned(),
        "a—λ".to_owned(),
        "。Ⅳ".to_owned(),
        "—1: x".to_owned(),
        "—\u{301}".to_owned(),
        "\u{10100}a".to_owned(),
        "\u{0080}a".to_owned(),
        "\u{e000}a".to_owned(),
    ];
    suffixes.extend((0..=127u8).map(|byte| format!("{}a", char::from(byte))));
    for padding in [0, 31, 255, 256, 4096] {
        for suffix in &suffixes {
            let text = format!("{}{suffix}", "a".repeat(padding));
            assert_eq!(
                RequiredPunctuationIntersection.count(&text),
                intersection.find_iter(&text).count(),
                "{text:?}"
            );
            assert_eq!(
                RequiredPunctuationDifference.count(&text),
                difference.find_iter(&text).count(),
                "{text:?}"
            );
        }
    }
}

#[test]
fn reverse_wildcard_prefix_guards_preserve_unicode_and_suffix_semantics() {
    let any_reference = regex::Regex::new(ReverseAnyRequiredPrefix.as_str())
        .expect("test fixture must compile or produce the expected match");
    let line_reference = regex::Regex::new(ReverseLineRequiredPrefix.as_str())
        .expect("test fixture must compile or produce the expected match");
    for padding in [0, 1, 16, 63, 255, 256, 257, 4096] {
        for suffix in [
            "",
            "emit",
            "emit ",
            "emit x",
            "emit/*",
            "emit/*x",
            "emit/*\n",
            "emit\u{0085}λ",
            "emit\u{2003}λ",
            "emit(x",
            "emit(x m y",
            "emit x emit y",
            "dispatch x",
            "dispatch/*λ",
            "dispatch\u{2003}λ",
            "dispatch x\n",
        ] {
            let text = format!("{}{suffix}", "λ ".repeat(padding));
            assert_eq!(
                ReverseAnyRequiredPrefix.count(&text),
                any_reference.find_iter(&text).count(),
                "{text:?}"
            );
            assert_eq!(
                ReverseLineRequiredPrefix.count(&text),
                line_reference.find_iter(&text).count(),
                "{text:?}"
            );
        }
        let dense = "emit".repeat(padding);
        assert_eq!(
            ReverseAnyRequiredPrefix.count(&dense),
            any_reference.find_iter(&dense).count(),
            "{dense:?}"
        );
    }
}

#[test]
fn fixed_class_counts_preserve_chunk_carry_and_nonoverlapping_remainders() {
    let reference = regex::Regex::new(HeldOutFixedRun.as_str())
        .expect("test fixture must compile or produce the expected match");
    let wide_reference = regex::Regex::new(HeldOutWideFixedRun.as_str())
        .expect("test fixture must compile or produce the expected match");
    let full_reference = regex::Regex::new(HeldOutFullFixedRun.as_str())
        .expect("test fixture must compile or produce the expected match");
    for padding in 0..66 {
        for length in [22, 23, 24, 30, 31, 32, 45, 46, 61, 62, 255, 256, 257, 1025] {
            let text = format!(
                "{}{}λ{}!{}",
                "!".repeat(padding),
                "a".repeat(length),
                "b".repeat(length + 1),
                "0".repeat(length + 2),
            );
            assert_eq!(
                HeldOutFixedRun.count(&text),
                reference.find_iter(&text).count(),
                "{text:?}"
            );
            let wide = text.replace('a', "A").replace('b', "B");
            assert_eq!(
                HeldOutWideFixedRun.count(&wide),
                wide_reference.find_iter(&wide).count(),
                "{wide:?}"
            );
            assert_eq!(
                HeldOutFullFixedRun.count(&wide),
                full_reference.find_iter(&wide).count(),
                "{wide:?}"
            );
        }
    }
}

regex!(
    MultiFieldRequiredTail,
    r"packet\s+(\d+)/(\d+)\s+layers end",
    dialect = Rust
);
#[test]
fn sparse_pair_guards_preserve_multifield_unicode_records() {
    let reference = regex::Regex::new(MultiFieldRequiredTail.as_str())
        .expect("test fixture must compile or produce the expected match");
    for length in [0, 63, 64, 255, 256, 257, 4096] {
        for background in ["x", "λ", "/", "/x"] {
            let prefix = background.repeat(length);
            for record in [
                "",
                "packet 12/34 layers end",
                "packet\u{2003}١٢/٣٤\u{202f}layers end",
                "packet 12/34 layers missing",
                "packet 12/34 layers end packet 56/78 layers end",
            ] {
                let text = format!("{prefix}{record}{prefix}");
                assert_eq!(
                    MultiFieldRequiredTail.count(&text),
                    reference.find_iter(&text).count(),
                    "{text:?}"
                );
            }
        }
    }
}

#[test]
fn suffix_record_probes_preserve_unicode_and_rejected_overlapping_candidates() {
    let mut samples = [
        "", "q", "qzq", "q1zq", "q١٢zq", "q1zq2zq", "zq1zq", ";q;", ";λq;", ";éq;", "qzq1zq",
        ";xq;yq;",
    ]
    .map(str::to_owned)
    .to_vec();
    for length in [63, 64, 65, 255, 256, 257, 4096] {
        for background in ["x", "q", "z", "λ"] {
            samples.push(format!("{}q١٢zq", background.repeat(length)));
            samples.push(format!("{};λq;", background.repeat(length)));
            samples.push(background.repeat(length));
        }
    }
    let haystacks = samples.iter().map(String::as_str).collect::<Vec<_>>();
    assert_parity(SuffixDigitRecord, SuffixDigitRecord.as_str(), &haystacks);
    assert_parity(SuffixWordRecord, SuffixWordRecord.as_str(), &haystacks);
    assert_parity(
        SuffixAlphabeticRecord,
        SuffixAlphabeticRecord.as_str(),
        &haystacks,
    );
}

#[test]
fn suffix_record_prefix_guards_preserve_later_and_unicode_candidates() {
    let mut samples = [
        "",
        SuffixUnderscoreDigitRecord.as_str(),
        LongSuffixClassRecord.as_str(),
        "q_12_tail",
        "q_١٢_tail",
        MediumSuffixDigitRecord.as_str(),
        "cache.items[12]_tail",
        "cache.items[١٢]_tail",
        "cache.items[no]_tail",
        "/namespace/segment.node/value?mode",
        "/namespace/segment.node/λ?mode",
        "/namespace/segment.node/?mode",
    ]
    .map(str::to_owned)
    .to_vec();
    for length in [63, 64, 65, 127, 128, 129, 4096] {
        for background in ["_tail", "tail", "λ", "?mode", "mode", "ab01_- ", "..."] {
            let background = background.repeat(length);
            samples.push(background.clone());
            samples.push(format!("{background}q_١٢_tail"));
            samples.push(format!("{background}item_١٢__"));
            samples.push(format!("{background}key λ.done()"));
            samples.push(format!("{background}cache.items[١٢]_tail"));
            samples.push(format!("{background}/namespace/segment.node/value?mode"));
        }
    }
    let haystacks = samples.iter().map(String::as_str).collect::<Vec<_>>();
    assert_parity(
        SuffixUnderscoreDigitRecord,
        SuffixUnderscoreDigitRecord.as_str(),
        &haystacks,
    );
    assert_parity(
        LongSuffixClassRecord,
        LongSuffixClassRecord.as_str(),
        &haystacks,
    );
    assert_parity(
        RepeatedSuffixDigitRecord,
        RepeatedSuffixDigitRecord.as_str(),
        &haystacks,
    );
    assert_parity(
        SpacedSuffixWordRecord,
        SpacedSuffixWordRecord.as_str(),
        &haystacks,
    );
    assert_parity(
        MediumSuffixDigitRecord,
        MediumSuffixDigitRecord.as_str(),
        &haystacks,
    );
}
regex!(NarrowWordToken, r"[ \t]+token[ \t]+!", dialect = Rust);
regex!(NullableWordContext, r"\s*word\s*#", dialect = Rust);
regex!(GreedySegmentPair, r"(?:.*[0-9a-zA-Z-_])\s", dialect = Rust);
regex!(GreedySegmentHeldout, r"[^;]*[abc][ \t;]", dialect = Rust);
regex!(GreedySegmentUnicode, r".*[A-Z][\sλ]", dialect = Rust);
regex!(GreedySegmentCaptured, r"(.*)([ab])(\s)", dialect = Rust);
regex!(
    EncodedAsciiFields,
    r"=\?([0-9a-zA-Z-_]+)\?B\?([+/0-9a-zA-Z]+=*)\?=",
    dialect = Rust
);
regex!(
    HeldoutAsciiFields,
    r":;([a-zA-Z0-9_-]+);C;([a-zA-Z0-9]+=*);:",
    dialect = Rust
);
regex!(
    DeprecatedRelease,
    r"\S+ \S+ is deprecated in v\d+\.\d+\+",
    dialect = Rust
);
regex!(
    RemovedRelease,
    r"\S+ \S+ was removed in r\d+\.\d+\!",
    dialect = Rust
);
regex!(
    FoldedEndpoint,
    r"(?mi)[a-zA-Z1-9%.]+interact.sh",
    dialect = Rust
);
regex!(
    HeldoutFoldedEndpoint,
    r"(?i)[a-z1-9%]+catalog.us",
    dialect = Rust
);
regex!(
    AliasedFoldedEndpoint,
    r"(?i)[a-z1-9%]+skylight.us",
    dialect = Rust
);
regex!(BoundedHexWord, r"\b[a-f0-9]{40,128}\b", dialect = Rust);
regex!(HeldoutBoundedWord, r"\b[a-c0-3]{16,48}\b", dialect = Rust);
regex!(
    FoldedDoctypeRecord,
    r"(?is)doctype\s+html\s?.*",
    dialect = Rust
);
regex!(
    HeldoutFoldedRecord,
    r"(?i)catalog\s+record.*",
    dialect = Rust
);
regex!(
    UnicodeSnapshotToken,
    r"\w+-snapshot-([a-z0-9]+)",
    dialect = Rust
);
regex!(
    HeldoutUnicodeReleaseToken,
    r"\w+-release-([a-f0-9]+)",
    dialect = Rust
);
regex!(
    UnicodeKeywordFields,
    r"(.*?)\s+(in|of)\s+(.*)",
    dialect = Rust
);
regex!(
    UnicodeNonemptyKeywordFields,
    r"([\s\S]*?)\s+(?:in|of)\s+(\S[\s\S]*)",
    dialect = Rust
);
regex!(
    HeldoutUnicodeKeywordFields,
    r"([\s\S]*?)\s+(?:as|to)\s+([\s\S]*)",
    dialect = Rust
);
regex!(
    AsciiFixedWordToken,
    r"\b(bkua_[a-z0-9]{40})\b",
    dialect = Rust
);
regex!(
    HeldoutAsciiFixedWordToken,
    r"\b(held_[a-f0-9]{16})\b",
    dialect = Rust
);
regex!(
    AsciiClassWord,
    r"\b[a-z]{2,}[A-Z][A-Za-z0-9]*\b",
    dialect = Rust
);
regex!(
    HeldoutAsciiClassWord,
    r"\b[a-y]{3,}[B-Z][A-Za-z0-9]*\b",
    dialect = Rust
);
regex!(
    SemanticVersion,
    r"-[v]?\d+\.\d+\.\d+([0-9A-Za-z-]+(\.[0-9A-Za-z-]+)*)?",
    dialect = Go
);

regex!(
    AnchoredLiteralAlternatives,
    r"^(?:filter|find|map|reject)|While$",
    dialect = Rust
);
regex!(
    HeldoutAnchoredLiterals,
    r"^(a|ab|λc)|(b|cc|λ)$",
    dialect = Rust
);
regex!(
    AnchoredDelimiterAlternatives,
    r"^.*!|\?[^?!]*$",
    dialect = Rust
);
regex!(HeldoutAnchoredDelimiters, r"^.*;|:[^:;]*$", dialect = Rust);
regex!(HeldoutNewlineSuffix, r"^.*;|\n[^\n;]*$", dialect = Rust);
regex!(SingleDigitMarker, r"\d+ x \d+", dialect = Rust);
regex!(HeldoutSingleDigitMarker, r"\d+ ; \d+", dialect = Rust);
regex!(BareDigitMarker, r"\d+x\d+", dialect = Rust);
regex!(HeldoutBareDigitMarker, r"\d+y\d+", dialect = Rust);
regex!(
    OffsetAnchoredRecord,
    r"(?:^|[/:])cache_files[/:](@[^/:]+[/:][^/:]+|[^/:]+)$",
    dialect = Rust
);
regex!(
    NativeOffsetAnchoredRecord,
    r"(?:^|[/:])cache_files[/:](@[^/:]+[/:][^/:]+|[^/:]+)$",
    dialect = JavaScript
);
regex!(
    BeginningPolicy,
    r#"(?:^|\s)--feature-policy=(?:"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|\S+)"#,
    dialect = Rust
);
regex!(
    NativeBeginningPolicy,
    r#"(?:^|[ \t\r\n\f])--feature-policy=(?:"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|\S+)"#,
    dialect = JavaScript
);
regex!(
    PrefixAlternatives,
    r#"\s+|/\*[\s\S]*?\*/|//[^\n]*(?:\n|$)|load\s*(?:"(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*')\s*;*"#,
    dialect = Rust
);
regex!(
    LazyPrefixAlternatives,
    r#"\s+?|/\*[\s\S]*?\*/|//[^\n]*(?:\n|$)|load\s*(?:"(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*')\s*;*"#,
    dialect = Rust
);
regex!(
    OverlappingClassAlternatives,
    r#"\s+|[\sa]+|/\*[\s\S]*?\*/|//[^\n]*(?:\n|$)|load\s*(?:"(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*')\s*;*"#,
    dialect = Rust
);
regex!(
    NativePrefixAlternatives,
    r#"[ \t\r\n\f]+|/\*[\s\S]*?\*/|//[^\n]*(?:\n|$)|load[ \t\r\n\f]*(?:"(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*')[ \t\r\n\f]*;*"#,
    dialect = JavaScript
);

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn assert_parity<R: Regex<str>>(compiled: R, pattern: &str, haystacks: &[&str]) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for haystack in haystacks {
        assert_eq!(
            compiled.count(haystack),
            reference.find_iter(haystack).count(),
            "{}: {pattern:?} on {haystack:?}",
            core::any::type_name::<R>()
        );
        assert_eq!(
            compiled.find_iter(haystack).count(),
            reference.find_iter(haystack).count(),
            "find parity for {pattern:?} on {haystack:?}"
        );
    }
}

#[test]
fn beginning_required_literal_scans_preserve_nullable_prefixes() {
    let mut samples = [
        "",
        "--feature-policy=yes",
        " --feature-policy=yes",
        ")--feature-policy=yes",
        "x--feature-policy=yes",
        ")--feature-policy=no --feature-policy=yes",
        "\t--feature-policy=\"with spaces\"",
        "\u{2003}--feature-policy='with spaces'",
        "β--feature-policy=no",
        "--feature-policy=\"escaped\\\"value\"",
        "--feature-policy=",
        "--feature-policy=yes --feature-policy=no",
    ]
    .map(str::to_owned)
    .to_vec();
    for length in [63, 64, 65, 255, 256, 257] {
        for prefix in [")", " "] {
            samples.push(format!(
                "{}{}--feature-policy=yes",
                "x".repeat(length),
                prefix
            ));
        }
    }
    let haystacks = samples.iter().map(String::as_str).collect::<Vec<_>>();
    assert_parity(BeginningPolicy, BeginningPolicy.as_str(), &haystacks);
    assert_parity(
        NativeBeginningPolicy,
        NativeBeginningPolicy.as_str(),
        &haystacks,
    );
    let reference = regex::Regex::new(BeginningPolicy.as_str())
        .expect("test fixture must compile or produce the expected match");
    let native_reference = regex::Regex::new(NativeBeginningPolicy.as_str())
        .expect("test fixture must compile or produce the expected match");
    for haystack in haystacks {
        let expected = reference
            .find_iter(haystack)
            .map(|m| m.range())
            .collect::<Vec<_>>();
        assert_eq!(
            BeginningPolicy
                .find_iter(haystack)
                .map(|m| m.range())
                .collect::<Vec<_>>(),
            expected,
            "{haystack:?}"
        );
        assert_eq!(
            NativeBeginningPolicy
                .find_iter(haystack)
                .map(|m| m.range())
                .collect::<Vec<_>>(),
            native_reference
                .find_iter(haystack)
                .map(|m| m.range())
                .collect::<Vec<_>>(),
            "{haystack:?}"
        );
    }
}

#[test]
fn required_class_prefix_probes_preserve_all_alternative_starts() {
    let mut samples = [
        "",
        " \t\n",
        "/*body*/",
        "/**/",
        "//",
        "//line\n",
        "load\"item\"",
        "load 'item';;",
        r"load\invalid",
        r#"\s+|/\*[\s\S]*?\*/|//|load\s*""#,
        r#""orphan" /*later*/"#,
        "*/ load'valid'",
        "\u{2003}load\"unicode\"",
        "β/*unicode body*/γ",
        "load\u{2003}'unicode gap'",
        "\"orphan\"\u{2003}",
        "/*unclosed",
        "load\"unterminated",
    ]
    .map(str::to_owned)
    .to_vec();
    for length in [63, 64, 65, 255, 256, 257, 4096] {
        for tail in [r"load\bad", "/*valid*/", " ", "β"] {
            samples.push(format!("{}\"orphan\"{tail}", "x".repeat(length)));
        }
        samples.push("\t \n".repeat(length));
        for separator in ["a", "x", "β", "load\"later\"", "\u{2003}"] {
            samples.push(format!("{}{separator} ", "\t".repeat(length)));
        }
    }
    let haystacks = samples.iter().map(String::as_str).collect::<Vec<_>>();
    assert_parity(PrefixAlternatives, PrefixAlternatives.as_str(), &haystacks);
    assert_parity(
        LazyPrefixAlternatives,
        LazyPrefixAlternatives.as_str(),
        &haystacks,
    );
    assert_parity(
        OverlappingClassAlternatives,
        OverlappingClassAlternatives.as_str(),
        &haystacks,
    );
    assert_parity(
        NativePrefixAlternatives,
        NativePrefixAlternatives.as_str(),
        &haystacks,
    );
    let reference = regex::Regex::new(PrefixAlternatives.as_str())
        .expect("test fixture must compile or produce the expected match");
    let native_reference = regex::Regex::new(NativePrefixAlternatives.as_str())
        .expect("test fixture must compile or produce the expected match");
    for haystack in haystacks {
        assert_eq!(
            PrefixAlternatives
                .find_iter(haystack)
                .map(|m| m.range())
                .collect::<Vec<_>>(),
            reference
                .find_iter(haystack)
                .map(|m| m.range())
                .collect::<Vec<_>>(),
            "{haystack:?}"
        );
        assert_eq!(
            NativePrefixAlternatives
                .find_iter(haystack)
                .map(|m| m.range())
                .collect::<Vec<_>>(),
            native_reference
                .find_iter(haystack)
                .map(|m| m.range())
                .collect::<Vec<_>>(),
            "{haystack:?}"
        );
    }
}

#[test]
fn beginning_alternative_offset_scans_preserve_start_classes_and_match_order() {
    let mut samples = [
        "",
        "cache_files/item",
        "/cache_files/item",
        ":cache_files:@scope:item",
        ")cache_files/item",
        "xcache_files/item",
        "cache_files",
        "/cache_files/",
        "/cache_files/item:cache_files/tail",
        "/cache_files/@scope/cache_files:item",
        "λ/cache_files/尾",
        "λcache_files/尾",
        "cache_files\n/item",
    ]
    .map(str::to_owned)
    .to_vec();
    for length in [0, 1, 31, 63, 64, 255, 256, 257, 511, 4096] {
        samples.extend([
            format!("{}/cache_files/item", "x".repeat(length)),
            format!("{})cache_files/item", "x".repeat(length)),
            format!("{}:cache_files:@scope:item", "λ".repeat(length)),
            format!("{}/cache_files/item:cache_files/tail", "_/".repeat(length)),
        ]);
    }
    let haystacks = samples.iter().map(String::as_str).collect::<Vec<_>>();
    assert_parity(
        OffsetAnchoredRecord,
        OffsetAnchoredRecord.as_str(),
        &haystacks,
    );
    assert_parity(
        NativeOffsetAnchoredRecord,
        NativeOffsetAnchoredRecord.as_str(),
        &haystacks,
    );
    let reference = regex::Regex::new(OffsetAnchoredRecord.as_str())
        .expect("test fixture must compile or produce the expected match");
    for haystack in haystacks {
        assert_eq!(
            OffsetAnchoredRecord
                .find_iter(haystack)
                .map(|matched| matched.range())
                .collect::<Vec<_>>(),
            reference
                .find_iter(haystack)
                .map(|matched| matched.range())
                .collect::<Vec<_>>(),
            "{haystack:?}"
        );
        assert_eq!(
            NativeOffsetAnchoredRecord
                .find_iter(haystack)
                .map(|matched| matched.range())
                .collect::<Vec<_>>(),
            reference
                .find_iter(haystack)
                .map(|matched| matched.range())
                .collect::<Vec<_>>(),
            "{haystack:?}"
        );
    }
}

#[test]
fn short_class_predecessors_preserve_word_boundaries_and_later_witnesses() {
    let mut samples = vec![
        AsciiClassWord.as_str().to_owned(),
        HeldoutAsciiClassWord.as_str().to_owned(),
        "abC abcD abcE0".to_owned(),
        "A Z abC abcD".to_owned(),
        "abCdeF abcD9".to_owned(),
        "λabCλ 🦀abcD🦀".to_owned(),
        "äbC äbcD".to_owned(),
        "aB aaBC aaaD".to_owned(),
    ];
    for length in [0, 1, 2, 3, 31, 32, 33, 255, 256, 257] {
        samples.push("a".repeat(length));
        samples.push("A".repeat(length));
        samples.push(format!("{} abC abcD", ".".repeat(length)));
        samples.push(format!("{}C", "a".repeat(length)));
    }
    let haystacks: Vec<_> = samples.iter().map(String::as_str).collect();
    assert_parity(AsciiClassWord, AsciiClassWord.as_str(), &haystacks);
    assert_parity(
        HeldoutAsciiClassWord,
        HeldoutAsciiClassWord.as_str(),
        &haystacks,
    );
}

#[test]
fn anchored_alternative_formulas_preserve_overlap_newlines_and_unicode() {
    let mut samples: Vec<String> = [
        "",
        "filter",
        "findWhile",
        "mapWhile",
        "While",
        "ab",
        "abcc",
        "acc",
        "λcλ",
        "λ",
        "aλ",
        "While\n",
        "filter\nWhile",
        "!?x",
        "?!?abc",
        "!\n?aaa",
        "?x\n!something",
        "?λ",
        "x!\r?λ",
        ";:x",
        ":;:abc",
        ";\n:aaa",
        ":x\n;something",
        ":λ",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    for length in [1, 7, 16, 31, 32, 63, 64, 65, 255, 256, 257, 4096, 8192] {
        samples.push("a".repeat(length));
        samples.push(format!("filter{}While", "x".repeat(length)));
        samples.push(format!("λ{}λ", "x".repeat(length)));
        samples.push(format!("λc{}\nλ", "λ".repeat(length)));
        samples.push(format!("!{}\n?尾", "λ".repeat(length)));
        samples.push(format!("\n!{}?尾", "λ".repeat(length)));
        samples.push(format!(";{}\n:尾", "λ".repeat(length)));
        samples.push(format!("\n;{}:尾", "λ".repeat(length)));
        samples.push(format!("aa\n{}!tail?", "x".repeat(length)));
        samples.push(format!("aa\n{}?tail!", "x".repeat(length)));
        samples.push(format!("aa\n{};tail:", "x".repeat(length)));
        samples.push(format!("aa\n{}:tail;", "x".repeat(length)));
    }
    let haystacks: Vec<_> = samples.iter().map(String::as_str).collect();
    assert_parity(
        AnchoredLiteralAlternatives,
        AnchoredLiteralAlternatives.as_str(),
        &haystacks,
    );
    assert_parity(
        HeldoutAnchoredLiterals,
        HeldoutAnchoredLiterals.as_str(),
        &haystacks,
    );
    assert_parity(
        AnchoredDelimiterAlternatives,
        AnchoredDelimiterAlternatives.as_str(),
        &haystacks,
    );
    assert_parity(
        HeldoutAnchoredDelimiters,
        HeldoutAnchoredDelimiters.as_str(),
        &haystacks,
    );
    assert_parity(
        HeldoutNewlineSuffix,
        HeldoutNewlineSuffix.as_str(),
        &haystacks,
    );
}
#[test]
fn long_word_token_punctuation_guards_preserve_later_tokens_and_boundaries() {
    let mut samples = vec![
        AsciiFixedWordToken.as_str().to_owned(),
        HeldoutAsciiFixedWordToken.as_str().to_owned(),
        format!("bkua_{} held_{}", "a".repeat(40), "b".repeat(16)),
        format!("λbkua_{}λ 🦀held_{}🦀", "a".repeat(40), "b".repeat(16)),
        format!("bkua_{} held_{}", "a".repeat(41), "b".repeat(17)),
        format!("bkua_{} held_{}", "a".repeat(39), "b".repeat(15)),
    ];
    for length in [0, 1, 31, 32, 255, 256, 257, 4096] {
        for prefix in ["a".repeat(length), "λ".repeat(length)] {
            samples.push(format!(
                "{prefix} bkua_{} held_{}",
                "a".repeat(40),
                "b".repeat(16)
            ));
        }
        samples.push("bkua".repeat(length));
        samples.push("held".repeat(length));
        samples.push(format!(
            "bkua{} bkua_{}",
            "x".repeat(length),
            "a".repeat(40)
        ));
        samples.push(format!(
            "held{} held_{}",
            "x".repeat(length),
            "b".repeat(16)
        ));
    }
    let haystacks: Vec<_> = samples.iter().map(String::as_str).collect();
    assert_parity(
        AsciiFixedWordToken,
        AsciiFixedWordToken.as_str(),
        &haystacks,
    );
    assert_parity(
        HeldoutAsciiFixedWordToken,
        HeldoutAsciiFixedWordToken.as_str(),
        &haystacks,
    );
}

#[test]
fn long_single_markers_preserve_unicode_digits_and_later_valid_fields() {
    let mut samples: Vec<String> = [
        "", "1 x 2", "3 ; 4", "١ x ٢", "٣ ; ٤", "1x2", "1 x2", "1x 2",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    for length in [32, 256, 257, 4096, 8192] {
        samples.push("x".repeat(length));
        samples.push(";".repeat(length));
        samples.push(format!("{} 1 x 2 ٣ ; ٤", "x".repeat(length)));
        samples.push(format!("{} ١ x ٢ 3 ; 4", ";".repeat(length)));
        samples.push(format!("{} 1x2 ٣y٤ ١x٢", "x".repeat(length)));
        samples.push(format!("{} λxλ λyλ 1x٢ 3y4", "λ".repeat(length)));
        samples.push("The fox has 13 reasons and status=200.\n".repeat(length / 32 + 1));
    }
    let haystacks: Vec<_> = samples.iter().map(String::as_str).collect();
    assert_parity(SingleDigitMarker, SingleDigitMarker.as_str(), &haystacks);
    assert_parity(
        HeldoutSingleDigitMarker,
        HeldoutSingleDigitMarker.as_str(),
        &haystacks,
    );
    assert_parity(BareDigitMarker, BareDigitMarker.as_str(), &haystacks);
    assert_parity(
        HeldoutBareDigitMarker,
        HeldoutBareDigitMarker.as_str(),
        &haystacks,
    );
}
#[test]
fn unicode_leading_keyword_filters_preserve_separators_and_nonempty_tails() {
    let mut samples = vec![
        UnicodeKeywordFields.as_str().to_owned(),
        UnicodeNonemptyKeywordFields.as_str().to_owned(),
        HeldoutUnicodeKeywordFields.as_str().to_owned(),
        "λ in value λ of value λ as value λ to value".to_owned(),
        "λ\u{2003}in\u{2003}value λ\u{202f}of\u{202f}value".to_owned(),
        "λ\u{2003}as\u{2003}value λ\u{202f}to\u{202f}value".to_owned(),
        "λ in  λ as ".to_owned(),
        "λinλ λofλ λasλ λtoλ".to_owned(),
    ];
    for length in [0, 1, 31, 32, 255, 256, 257, 4096] {
        for prefix in ["a".repeat(length), "λ".repeat(length)] {
            samples.push(prefix.clone());
            samples.push(format!("{prefix} in value of value as value to value"));
            samples.push(format!("{prefix}inside offset aside total"));
            samples.push(format!("{prefix}\n in value\n as value"));
        }
    }
    let haystacks: Vec<_> = samples.iter().map(String::as_str).collect();
    assert_parity(
        UnicodeKeywordFields,
        UnicodeKeywordFields.as_str(),
        &haystacks,
    );
    assert_parity(
        UnicodeNonemptyKeywordFields,
        UnicodeNonemptyKeywordFields.as_str(),
        &haystacks,
    );
    assert_parity(
        HeldoutUnicodeKeywordFields,
        HeldoutUnicodeKeywordFields.as_str(),
        &haystacks,
    );
}

#[test]
fn positional_count_prefix_scanners_preserve_unicode_spans_and_nonoverlap() {
    let mut samples = vec![
        UnicodeSnapshotToken.as_str().to_owned(),
        HeldoutUnicodeReleaseToken.as_str().to_owned(),
        "one-snapshot-abc one-release-af0".to_owned(),
        "世界-snapshot-abc λ-release-ab1".to_owned(),
        "a-snapshot-b-snapshot-c a-release-b-release-c".to_owned(),
        "-snapshot-abc -release-af0".to_owned(),
        "😀x-snapshot-ab 🦀y-release-af".to_owned(),
    ];
    for length in [0, 1, 31, 32, 255, 256, 257, 4096] {
        samples.push("snapshot".repeat(length));
        samples.push("release".repeat(length));
        samples.push(format!(
            "{}snapshot{}",
            "x".repeat(length),
            "y".repeat(length)
        ));
        samples.push(format!(
            "{} one-snapshot-ab one-release-af",
            "λ".repeat(length)
        ));
    }
    let haystacks: Vec<_> = samples.iter().map(String::as_str).collect();
    assert_parity(
        UnicodeSnapshotToken,
        UnicodeSnapshotToken.as_str(),
        &haystacks,
    );
    assert_parity(
        HeldoutUnicodeReleaseToken,
        HeldoutUnicodeReleaseToken.as_str(),
        &haystacks,
    );
    let reference = regex::Regex::new(UnicodeSnapshotToken.as_str())
        .expect("test fixture must compile or produce the expected match");
    for haystack in haystacks {
        assert_eq!(
            UnicodeSnapshotToken.is_match(haystack),
            reference.is_match(haystack)
        );
    }
}

#[test]
fn folded_ascii_record_prefixes_preserve_unicode_haystacks_and_later_records() {
    let mut samples = vec![
        FoldedDoctypeRecord.as_str().to_owned(),
        HeldoutFoldedRecord.as_str().to_owned(),
        "DOCTYPE HTML payload".to_owned(),
        "CATALOG RECORD payload".to_owned(),
        "doctype\u{2003}html λ".to_owned(),
        "catalog\u{2003}record λ".to_owned(),
        "doctype".repeat(1024),
        "catalog".repeat(1024),
    ];
    for length in [0, 1, 31, 32, 255, 256, 257, 4096] {
        for prefix in ["a".repeat(length), "λ".repeat(length)] {
            samples.push(prefix.clone());
            samples.push(format!("{prefix} doctype html λ"));
            samples.push(format!("{prefix} catalog record λ"));
            samples.push(format!("{prefix} doctype missing doctype HTML valid"));
            samples.push(format!("{prefix} catalog missing CATALOG RECORD valid"));
        }
    }
    let haystacks: Vec<_> = samples.iter().map(String::as_str).collect();
    assert_parity(
        FoldedDoctypeRecord,
        FoldedDoctypeRecord.as_str(),
        &haystacks,
    );
    assert_parity(
        HeldoutFoldedRecord,
        HeldoutFoldedRecord.as_str(),
        &haystacks,
    );
}

#[test]
fn bounded_word_misses_preserve_limits_separators_and_unicode_boundaries() {
    let mut samples = vec![
        BoundedHexWord.as_str().to_owned(),
        HeldoutBoundedWord.as_str().to_owned(),
        format!("{} {}", "a".repeat(129), "b".repeat(40)),
        format!("{} {}", "a".repeat(32), "b".repeat(32)),
        format!("λ{}λ", "a".repeat(40)),
        format!("🦀{}🦀", "a".repeat(40)),
        format!("z{}z", "a".repeat(40)),
    ];
    for length in [
        0, 1, 15, 16, 39, 40, 48, 49, 127, 128, 129, 255, 256, 257, 4096,
    ] {
        samples.push("a".repeat(length));
        samples.push("2".repeat(length));
        samples.push(format!(".{}.", "a".repeat(length)));
    }
    let haystacks: Vec<_> = samples.iter().map(String::as_str).collect();
    assert_parity(BoundedHexWord, BoundedHexWord.as_str(), &haystacks);
    assert_parity(HeldoutBoundedWord, HeldoutBoundedWord.as_str(), &haystacks);
}

#[test]
fn required_byte_predecessors_preserve_unicode_digits_and_later_records() {
    let mut samples = vec![
        String::new(),
        DeprecatedRelease.as_str().to_owned(),
        RemovedRelease.as_str().to_owned(),
        "aa bb is deprecated in v1.2+".to_owned(),
        "λ μ is deprecated in v١.٢+".to_owned(),
        "aa bb was removed in r1.2!".to_owned(),
        "λ μ was removed in r١.٢!".to_owned(),
        "+ \\+ \\! 1+ 2! aa bb is deprecated in v3.4+".to_owned(),
    ];
    for length in [0, 1, 31, 32, 63, 64, 255, 256, 257, 4096] {
        samples.extend([
            format!("{} aa bb is deprecated in v1.2+", "\\+".repeat(length)),
            format!("{} aa bb was removed in r1.2!", "λ!".repeat(length)),
            "aa bb is deprecated in v1.2+ aa bb was removed in r3.4! ".repeat(length),
        ]);
    }
    let samples = samples.iter().map(String::as_str).collect::<Vec<_>>();
    assert_parity(DeprecatedRelease, DeprecatedRelease.as_str(), &samples);
    assert_parity(RemovedRelease, RemovedRelease.as_str(), &samples);
}

#[test]
fn folded_fragment_predecessors_preserve_unicode_fallback_and_later_matches() {
    let mut samples = vec![
        String::new(),
        FoldedEndpoint.as_str().to_owned(),
        HeldoutFoldedEndpoint.as_str().to_owned(),
        "ainteract.sh 1INTERACTxSH %interact.sh".to_owned(),
        "acatalog.us 1CATALOGxUS %catalog.us".to_owned(),
        "\u{17f}INTERACTxSH \u{212a}interact.\u{17f}h \u{3bb} acatalog.us".to_owned(),
        "+interact.sh +catalog.us ainteract.sh acatalog.us".to_owned(),
        "interact.sh catalog.us".to_owned(),
        "askylight.us a\u{17f}kylight.us aS\u{212a}YLIGHTxUS".to_owned(),
    ];
    for length in [0, 1, 31, 32, 63, 64, 255, 256, 257, 4096] {
        samples.extend([
            format!(
                "{} ainteract.sh acatalog.us",
                "+INTERACT.SH ".repeat(length)
            ),
            format!("{} ainteract.ſh acatalog.uſ", "λ".repeat(length)),
            "ainteract.sh acatalog.us ".repeat(length),
        ]);
    }
    let samples = samples.iter().map(String::as_str).collect::<Vec<_>>();
    assert_parity(FoldedEndpoint, FoldedEndpoint.as_str(), &samples);
    assert_parity(
        HeldoutFoldedEndpoint,
        HeldoutFoldedEndpoint.as_str(),
        &samples,
    );
    assert_parity(
        AliasedFoldedEndpoint,
        AliasedFoldedEndpoint.as_str(),
        &samples,
    );
}

#[test]
fn fixed_field_prefix_probes_preserve_valid_later_records() {
    let mut samples = vec![
        String::new(),
        "=".to_owned(),
        "=\\?".to_owned(),
        ":".to_owned(),
        ":x".to_owned(),
        "=\\? =?UTF-8?B?YWJj?=".to_owned(),
        ":x :;abc;C;YWJj;:".to_owned(),
        EncodedAsciiFields.as_str().to_owned(),
        "=?UTF-8?B?YWJj?= :;abc;C;YWJj;:".to_owned(),
    ];
    for length in [31, 32, 63, 64, 65, 255, 256, 257, 4096] {
        samples.extend([
            format!("={} ?B? :x {} ;C;", "\\".repeat(length), "λ".repeat(length)),
            format!("={} =?UTF-8?B?YWJj?=", "\\".repeat(length)),
            format!(":x{} :;abc;C;YWJj;:", "λ".repeat(length)),
            "=?UTF-8?B?YWJj?= :;abc;C;YWJj;: λ ".repeat(length),
        ]);
    }
    let samples = samples.iter().map(String::as_str).collect::<Vec<_>>();
    assert_parity(EncodedAsciiFields, EncodedAsciiFields.as_str(), &samples);
    assert_parity(HeldoutAsciiFields, HeldoutAsciiFields.as_str(), &samples);
}

#[test]
fn greedy_segment_pairs_preserve_line_separators_and_unicode_suffixes() {
    let pieces = [
        "", "a", "b", "A", "_", "0", " ", "\t", "\n", ";", "[", "\\", "λ", "\u{2003}",
    ];
    let mut samples = vec![
        "a b c \na b\nAλAλ\n".to_owned(),
        "a\nb\n\n".to_owned(),
        "a;ab;\nabc;".to_owned(),
        "A\u{2003}Aλ\nAλA ".to_owned(),
    ];
    for first in pieces {
        for second in pieces {
            for third in pieces {
                samples.push(format!("{first}{second}{third}"));
            }
        }
    }
    for length in [0, 1, 31, 32, 63, 64, 255, 256, 257, 4096] {
        samples.extend([
            format!("{}a \nb \nAλ", "λ".repeat(length)),
            "a b \nAλ\nab;".repeat(length),
        ]);
    }
    for length in [31, 32, 33, 63, 64, 65] {
        samples.extend([
            format!("{}a ", "a".repeat(length - 2)),
            format!("{}\nAλ", "a".repeat(length - 4)),
        ]);
    }
    let samples = samples.iter().map(String::as_str).collect::<Vec<_>>();
    assert_parity(GreedySegmentPair, GreedySegmentPair.as_str(), &samples);
    assert_parity(
        GreedySegmentHeldout,
        GreedySegmentHeldout.as_str(),
        &samples,
    );
    assert_parity(
        GreedySegmentUnicode,
        GreedySegmentUnicode.as_str(),
        &samples,
    );
    assert_parity(
        GreedySegmentCaptured,
        GreedySegmentCaptured.as_str(),
        &samples,
    );
}

#[test]
fn delimited_word_tokens_preserve_unicode_spacing_and_nonoverlap() {
    let pieces = [
        "", "eq", "ne", "token", "word", "'", ";", "!", "#", " ", "\t", "\n", "\u{0085}",
        "\u{00a0}", "\u{2003}", "λ",
    ];
    let mut samples = vec![
        " eq ' eq ' ".to_owned(),
        "\u{2003}eq\u{00a0}'".to_owned(),
        " neq ' eq' eq '".to_owned(),
        "\tne\n;\ttoken ! word#".to_owned(),
    ];
    for first in pieces {
        for second in pieces {
            for third in pieces {
                samples.push(format!("{first}{second}{third}"));
            }
        }
    }
    for length in [0, 1, 31, 32, 63, 64, 255, 256, 257, 4096] {
        samples.extend([
            format!("{} eq '\u{2003}ne ; token !", "a".repeat(length)),
            format!("{} eq '\u{2003}ne ; token !", "λ".repeat(length)),
            " eq ' ne ;\ttoken !".repeat(length),
        ]);
    }
    let samples = samples.iter().map(String::as_str).collect::<Vec<_>>();
    assert_parity(RequiredWordToken, RequiredWordToken.as_str(), &samples);
    assert_parity(CapturedWordToken, CapturedWordToken.as_str(), &samples);
    assert_parity(NarrowWordToken, NarrowWordToken.as_str(), &samples);
    assert_parity(NullableWordContext, NullableWordContext.as_str(), &samples);
}

#[test]
fn common_prefix_class_suffixes_preserve_priority_and_non_overlap() {
    assert_parity(
        WebpackModules,
        r"node_modules[/\\]webpack|node_modules[/\\]css-loader",
        &[
            "",
            "node_modules/webpack",
            r"node_modules\css-loader",
            "node_modules/webpacknode_modules/css-loader",
            "node_modules|webpack node_modules/css",
            &" node_modules/webpack node_modules\\css-loader".repeat(2_048),
        ],
    );
}

#[test]
fn exact_bytes_use_stable_counts() {
    let dense = ":,,::,x".repeat(8_192);
    assert_parity(Colon, r":", &["", ":", "::", ",:x:", dense.as_str(), "é："]);
    assert_parity(Comma, r",", &["", ",", ",,", ":,x,", dense.as_str(), "é，"]);
}

#[test]
fn multiline_maximal_tail_preserves_line_semantics() {
    assert_parity(
        QuotedLine,
        r"(?m)^>(?:[^\n]*)",
        &[
            "",
            ">",
            ">\n>",
            "x\n>quoted\nplain\n>\r\n",
            "x>not-a-line\n>>nested",
            &">quoted\nplain\n".repeat(4_096),
        ],
    );
    assert_eq!(
        QuotedLine
            .find("x\n>quoted\n")
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        ">quoted"
    );
}

#[test]
fn semver_counts_preserve_unicode_and_captures() {
    assert_parity(
        SemanticVersion,
        r"-[v]?\d+\.\d+\.\d+([0-9A-Za-z-]+(\.[0-9A-Za-z-]+)*)?",
        &[
            "",
            "-1.2.3",
            "-v١.٢.٣",
            "-1.2.3-alpha.beta",
            "-v1.2 -1.2.3.",
            &"-v1.2.3-alpha.beta ".repeat(2_048),
        ],
    );
    let captures = SemanticVersion
        .captures("-v1.2.3-alpha.beta")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "-alpha.beta"
    );
    assert_eq!(
        captures
            .get(2)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        ".beta"
    );
}
