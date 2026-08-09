#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    FoldedCredentials,
    r"(?i)(sk-[a-zA-Z0-9]{8,}|sk_live_[a-zA-Z0-9]+|Bearer\s+[a-zA-Z0-9._\-]+|(?:key|token)=[a-zA-Z0-9._\-]+)",
    dialect = Go
);
regex!(
    ApiCredentials,
    r"(?:sk-[a-zA-Z0-9_\-\^=]{20,}|api-key-[a-zA-Z0-9_\-]{16,}|AIza[0-9A-Za-z\-_]{35}|ghp_[0-9A-Za-z]{36}|github_pat_[0-9A-Za-z_]{22,}|glpat-[0-9A-Za-z\-_]{20,}|hf_[0-9A-Za-z]{34}|eyJ[a-zA-Z0-9_\-]{20,}\.[a-zA-Z0-9_\-]{20,}\.[a-zA-Z0-9_\-]{20,}|AKIA[0-9A-Z]{16}|Bearer\s+[A-Za-z0-9_\-\\.=]{20,})",
    dialect = Go
);
regex!(
    MixedPrefixes,
    r"(?i)(alpha-[a-z]{3,}|BETA_TOKEN=[a-z]+|gamma\s+[a-z]{2,})",
    dialect = Rust
);

fn reference_count(pattern: &str, haystack: &str) -> usize {
    regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match")
        .find_iter(haystack)
        .count()
}

regex!(OptionalLiteralPrefix, r"spark|z?word", dialect = Rust);
regex!(
    CapturedOptionalLiteralPrefix,
    r"(spark)|(z?word)",
    dialect = Rust
);
regex!(OptionalTypePrefix, r"float|u?int", dialect = Rust);
regex!(CompetingLiteralPrefix, r"zabc|abc|zab", dialect = Rust);
regex!(OverlappingLiteralSuffix, r"zabc|abc|bcd", dialect = Rust);
regex!(DisjointWords, r"cobalt|clover|ivory", dialect = Rust);
regex!(
    DisjointLibraries,
    r"acorn|astring|escape-html",
    dialect = Rust
);
regex!(
    TerminalWords,
    r"(?:azure|ochre|indigo|amber)!",
    dialect = Rust
);
regex!(
    TerminalSuffixes,
    r"alpha!|pha!|beta!|gamma!",
    dialect = Rust
);
regex!(
    TerminalFunctions,
    r"(?:gradient|element|cross-fade|image)\(",
    dialect = Rust
);
regex!(
    ShaderTypeTerminals,
    r"(b|i|u|)(vec|mat)([2-4])",
    dialect = Rust
);
regex!(
    HeldOutTerminals,
    r"(x|y|z|)(cobalt|ivory)([2-4])",
    dialect = Rust
);
regex!(
    CompetingTerminals,
    r"(b|i|u|)(xxbaz2yy|baz)([2-4])",
    dialect = Rust
);
regex!(
    IncompleteTerminalProduct,
    r"([biu]?)(x?)(alpha2|bravo3|delta4)",
    dialect = Rust
);

regex!(FieldNames, r" (TITLE|KEY)=", dialect = Rust);
regex!(FieldTags, r"\t(CODE|TAG):", dialect = Rust);
regex!(PrefixedTriples, r"~(4C|4D|5A|5B)", dialect = Rust);
regex!(OtherTriples, r"!(a1|a2|b3|b4)", dialect = Rust);
regex!(
    TerminalDeclarationKeywords,
    r"(?:let|const)\b",
    dialect = Rust
);
regex!(
    TerminalTypeKeywords,
    r"(?:var|interface|enum)\b",
    dialect = Rust
);
regex!(CapturedTerminalKeywords, r"(let|const)\b", dialect = Rust);
regex!(
    TerminalOverlappingKeywords,
    r"(?:foo|foobar)\b",
    dialect = Rust
);
regex!(
    TerminalThreeOverlappingKeywords,
    r"(?:foo|foobar|food)\b",
    dialect = Rust
);
regex!(
    TerminalOffsetKeywords,
    r"(?:abc|abcd|bcde)\b",
    dialect = Rust
);

#[test]
fn terminal_keyword_boundaries_allow_prefix_words_and_preserve_unicode_tails() {
    fn parity(matcher: &impl Regex<str>) {
        let reference = regex::Regex::new(matcher.as_str())
            .expect("test fixture must compile or produce the expected match");
        for padding in [0, 1, 31, 32, 255, 256, 257, 4096] {
            for piece in [
                "",
                "let",
                "const",
                "prefixlet",
                "constlet",
                "letconst",
                "const-let",
                "var",
                "interface",
                "enum",
                "interfacevar",
                "foo",
                "foobar",
                "foofoobar",
                "food",
                "foofood",
                "abc",
                "abcd",
                "bcde",
                "abcbcd",
            ] {
                for tail in [
                    "",
                    " ",
                    "_",
                    "x",
                    "\u{3b1}",
                    "\u{301}",
                    "\u{663}",
                    "\u{1f680}",
                ] {
                    let text = format!("\u{3b2}{}{piece}{tail}", "x".repeat(padding));
                    assert_eq!(
                        matcher.count(&text),
                        reference.find_iter(&text).count(),
                        "{}: {text:?}",
                        matcher.as_str(),
                    );
                    assert_eq!(
                        matcher.count(&text),
                        matcher.find_iter(&text).count(),
                        "{}: {text:?}",
                        matcher.as_str(),
                    );
                }
            }
        }
    }
    parity(&TerminalDeclarationKeywords);
    parity(&CapturedTerminalKeywords);
    parity(&TerminalTypeKeywords);
    parity(&TerminalOverlappingKeywords);
    parity(&TerminalThreeOverlappingKeywords);
    parity(&TerminalOffsetKeywords);
    let captures = CapturedTerminalKeywords
        .captures("prefixconst")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "const"
    );
}

#[test]
fn prefixed_triples_preserve_adjacent_matches_and_partial_witnesses() {
    fn parity(matcher: &impl Regex<str>) {
        let reference = regex::Regex::new(matcher.as_str())
            .expect("test fixture must compile or produce the expected match");
        for length in [0, 1, 31, 32, 255, 256, 257, 4096] {
            for filler in ["x", "~", "!", "4", "a", "λ"] {
                for piece in [
                    "~4C", "~4D", "~5A", "~5B", "!a1", "!a2", "!b3", "!b4", "~", "~4", "~4A",
                    "~~4C", "!", "!b", "!!a1", "",
                ] {
                    let text = format!("{piece}{}{piece}{piece}", filler.repeat(length));
                    assert_eq!(
                        matcher.count(&text),
                        reference.find_iter(&text).count(),
                        "{}: {text:?}",
                        matcher.as_str(),
                    );
                }
            }
        }
        for text in ["~4C~4D~5A~5B".repeat(512), "!a1!a2!b3!b4".repeat(512)] {
            assert_eq!(matcher.count(&text), reference.find_iter(&text).count());
        }
    }
    parity(&PrefixedTriples);
    parity(&OtherTriples);
}

#[test]
fn disjoint_field_body_probes_preserve_counts_at_dispatch_and_slice_edges() {
    fn parity(matcher: &impl Regex<str>) {
        let reference = regex::Regex::new(matcher.as_str())
            .expect("test fixture must compile or produce the expected match");
        for length in [0, 1, 31, 32, 255, 256, 257, 4096] {
            for filler in ["x", "=", ":", "T", "K", "λ", " "] {
                for piece in [
                    "", " TITLE=", " KEY=", "\tCODE:", "\tTAG:", "TITLE=", "KEY=", " TITLE", "T",
                    "K", "\tCOD:", "\tTAG",
                ] {
                    let text = format!(
                        "{piece}{}{piece} TITLE= KEY=\tCODE:\tTAG:{}{piece}",
                        filler.repeat(length),
                        filler.repeat(length),
                    );
                    assert_eq!(
                        matcher.count(&text),
                        reference.find_iter(&text).count(),
                        "{}: {text:?}",
                        matcher.as_str(),
                    );
                }
            }
        }
        for text in [
            " TITLE= KEY=".repeat(512),
            "\tCODE:\tTAG:".repeat(512),
            "TITLEKEYCODETAG=:".repeat(512),
        ] {
            assert_eq!(matcher.count(&text), reference.find_iter(&text).count());
        }
    }
    parity(&FieldNames);
    parity(&FieldTags);
}

#[test]
fn disjoint_literal_triple_probes_preserve_matches_after_skipped_prefixes() {
    let words = regex::Regex::new(DisjointWords.as_str())
        .expect("test fixture must compile or produce the expected match");
    let libraries = regex::Regex::new(DisjointLibraries.as_str())
        .expect("test fixture must compile or produce the expected match");
    let parity = |text: &str| {
        assert_eq!(
            DisjointWords.count(text),
            words.find_iter(text).count(),
            "{text:?}"
        );
        assert_eq!(
            DisjointLibraries.count(text),
            libraries.find_iter(text).count(),
            "{text:?}"
        );
    };
    let pieces = [
        "cobalt",
        "clover",
        "ivory",
        "acorn",
        "astring",
        "escape-html",
        "co",
        "as",
        "cs",
        "ov",
        "λ",
        " ",
    ];
    parity("");
    for first in pieces {
        for second in pieces {
            for third in pieces {
                parity(&format!("{first}{second}{third}"));
            }
        }
    }
    for length in [31, 32, 63, 64, 255, 256, 257, 4096] {
        for prefix in ["a", "cs", "ov", "λ"] {
            parity(&format!(
                "{}cobaltcloverivoryacornastringescape-html",
                prefix.repeat(length)
            ));
            parity(&format!(
                "{}cobaltcloverivoryacornastringescape-html{}",
                prefix.repeat(length),
                prefix.repeat(length)
            ));
        }
        for suffix in [
            "cobalt",
            "clover",
            "ivory",
            "acorn",
            "astring",
            "escape-html",
        ] {
            parity(&format!(
                "{}{suffix}{}",
                "x".repeat(length),
                "y".repeat(length)
            ));
        }
        parity(&"cobalt clover ivory acorn astring escape-html ".repeat(length));
    }
}

#[test]
fn terminal_literal_counts_preserve_suffixes_and_short_input_dispatch() {
    fn parity(matcher: &impl Regex<str>, samples: &[String]) {
        let reference = regex::Regex::new(matcher.as_str())
            .expect("test fixture must compile or produce the expected match");
        for text in samples {
            assert_eq!(
                matcher.count(text),
                reference.find_iter(text).count(),
                "{}: {text:?}",
                matcher.as_str()
            );
        }
    }
    let pieces = [
        "azure!",
        "ochre!",
        "indigo!",
        "amber!",
        "alpha!",
        "pha!",
        "beta!",
        "gamma!",
        "gradient(",
        "image(",
        "element(",
        "cross-fade(",
        "!",
        "(",
        "λ",
    ];
    let mut samples = vec![String::new()];
    for first in pieces {
        for second in pieces {
            for third in pieces {
                samples.push(format!("{first}{second}{third}"));
            }
        }
    }
    for length in [31, 32, 63, 64, 255, 256, 257, 4096] {
        samples.push(format!("{}azure!alpha!gradient(", "a".repeat(length)));
        samples.push(format!("{}λimage(amber!pha!", "!".repeat(length)));
        for suffix in ["azure!", "alpha!", "image("] {
            samples.push(format!("{}{}", "a".repeat(length - suffix.len()), suffix));
        }
    }
    parity(&TerminalWords, &samples);
    parity(&TerminalSuffixes, &samples);
    parity(&TerminalFunctions, &samples);
}

fn assert_shared_literal_count_parity(
    matcher: &impl Regex<str>,
    reference: &regex::Regex,
    text: &str,
) {
    assert_eq!(
        matcher.count(text),
        reference.find_iter(text).count(),
        "{text:?}"
    );
    assert_eq!(
        matcher
            .find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect::<Vec<_>>(),
        reference
            .find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect::<Vec<_>>(),
        "{text:?}"
    );
    for offset in text.char_indices().map(|(at, _)| at).chain([text.len()]) {
        let ours = matcher.captures_at(text, offset);
        let theirs = reference.captures_at(text, offset);
        for group in 0..matcher.captures_len() {
            assert_eq!(
                ours.as_ref()
                    .and_then(|caps| caps.get(group))
                    .map(|m| (m.start(), m.end())),
                theirs
                    .as_ref()
                    .and_then(|caps| caps.get(group))
                    .map(|m| (m.start(), m.end())),
                "{text:?}, offset {offset}, group {group}"
            );
        }
    }
}

#[test]
fn shared_literal_counts_preserve_terminal_products_prefixes_and_captures() {
    fn check(matcher: &impl Regex<str>) {
        let reference = regex::Regex::new(matcher.as_str())
            .expect("test fixture must compile or produce the expected match");
        let pieces = [
            "",
            "bbvec2",
            "vec٢",
            "vec2",
            "bmat3",
            "uvec4",
            "imat2",
            "vec3mat4",
            "vec5",
            "mat",
            "xcobalt2ivory4",
            "ycobalt3zivory2",
            "cobalt3",
            "xxbaz2yy3baz2",
            "alpha3bravo2",
            "xdelta4",
            "bbravo3",
            "λ",
            "234",
        ];
        for first in pieces {
            for second in pieces {
                assert_shared_literal_count_parity(
                    matcher,
                    &reference,
                    &format!("{first}{second}"),
                );
            }
        }
        for length in [31, 32, 63, 64, 255, 256, 257, 512] {
            let text = format!(
                "{}vec2bmat3uvec4xcobalt2ivory4xxbaz2yy3alpha3bravo2{}",
                "a".repeat(length),
                "234".repeat(length),
            );
            assert_shared_literal_count_parity(matcher, &reference, &text);
        }
    }
    check(&ShaderTypeTerminals);
    check(&HeldOutTerminals);
    check(&CompetingTerminals);
    check(&IncompleteTerminalProduct);
}

#[test]
fn optional_literal_prefix_counts_preserve_competition_and_overlap() {
    fn parity(matcher: &impl Regex<str>, samples: &[String]) {
        let reference = regex::Regex::new(matcher.as_str())
            .expect("test fixture must compile or produce the expected match");
        for text in samples {
            assert_eq!(
                matcher.count(text),
                reference.find_iter(text).count(),
                "{}: {text:?}",
                matcher.as_str()
            );
        }
    }
    let pieces = [
        "spark", "word", "zword", "float", "int", "uint", "z", "zab", "abc", "bcd", "λ",
    ];
    let mut samples = vec![
        String::new(),
        "λword".to_owned(),
        "λfloat".to_owned(),
        "𐀀word".to_owned(),
        "𐀀int".to_owned(),
        "rλwordtλfloat".to_owned(),
    ];
    for first in pieces {
        for second in pieces {
            for third in pieces {
                samples.push(format!("{first}{second}{third}"));
            }
        }
    }
    for length in [31, 32, 63, 64, 255, 256, 257, 4096] {
        samples.push(format!(
            "{}sparkzwordworduintfloatint{}",
            "a".repeat(length),
            "λ".repeat(length)
        ));
        samples.push("sparkwordzworduintfloatintzabcbcd ".repeat(length));
    }
    parity(&OptionalLiteralPrefix, &samples);
    parity(&CapturedOptionalLiteralPrefix, &samples);
    parity(&OptionalTypePrefix, &samples);
    parity(&CompetingLiteralPrefix, &samples);
    parity(&OverlappingLiteralSuffix, &samples);
}

#[test]
fn credential_prefix_count_preserves_priority_captures_and_non_overlap() {
    let pattern = r"(?i)(sk-[a-zA-Z0-9]{8,}|sk_live_[a-zA-Z0-9]+|Bearer\s+[a-zA-Z0-9._\-]+|(?:key|token)=[a-zA-Z0-9._\-]+)";
    for haystack in [
        "",
        "SK-abcdefgh sk_live_ABC123",
        "Bearer abc.def token=value key=next",
        "sk-short bearer",
        "prefixSK-12345678suffix",
        "token=oneTOKEN=two",
        "σκ-token=unicode",
        "ſK-abcdefgh",
        "sk-abcdefgſ",
        "BEARER\u{2003}Abc.Def",
    ] {
        assert_eq!(
            FoldedCredentials.count(haystack),
            reference_count(pattern, haystack),
            "{haystack:?}"
        );
    }
    let haystack = "x BEARER Abc.Def y";
    assert_eq!(
        FoldedCredentials
            .captures(haystack)
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("BEARER Abc.Def")
    );
    assert_eq!(
        FoldedCredentials
            .find("ſK-abcdefgh")
            .map(|matched| matched.as_str()),
        regex::Regex::new(pattern)
            .expect("test fixture must compile or produce the expected match")
            .find("ſK-abcdefgh")
            .map(|matched| matched.as_str())
    );
}

#[test]
fn dense_failed_prefixes_make_linear_progress() {
    let mut haystack = "Bearer".repeat(1_366);
    haystack.push_str(" Bearer valid_token");
    assert_eq!(FoldedCredentials.count(&haystack), 1);

    let misses = "Bearer".repeat(10_923);
    assert_eq!(FoldedCredentials.count(&misses), 0);

    let mixed_misses = "bearerTOKENkeysk_live_".repeat(4_096);
    assert_eq!(
        FoldedCredentials.count(&mixed_misses),
        reference_count(
            r"(?i)(sk-[a-zA-Z0-9]{8,}|sk_live_[a-zA-Z0-9]+|Bearer\s+[a-zA-Z0-9._\-]+|(?:key|token)=[a-zA-Z0-9._\-]+)",
            &mixed_misses,
        )
    );

    // Matches between dense and sparse stretches switch the scan back and forth.
    let toggling = [
        "Bearer".repeat(40),
        " TOKEN=a.b ".to_owned(),
        "x".repeat(200),
        "sk-ABCDEFGH1 ".to_owned(),
        "kbstKBST".repeat(30),
        "KEY=v bearer\tq_".to_owned(),
        "sk_live_".repeat(9),
        "Sk_LiVe_Z".to_owned(),
    ]
    .concat()
    .repeat(50);
    assert_eq!(
        FoldedCredentials.count(&toggling),
        reference_count(
            r"(?i)(sk-[a-zA-Z0-9]{8,}|sk_live_[a-zA-Z0-9]+|Bearer\s+[a-zA-Z0-9._\-]+|(?:key|token)=[a-zA-Z0-9._\-]+)",
            &toggling,
        )
    );
}

#[test]
fn dense_candidate_windows_match_reference_across_gaps_and_long_tails() {
    let credentials = regex::Regex::new(
        r"(?i)(sk-[a-zA-Z0-9]{8,}|sk_live_[a-zA-Z0-9]+|Bearer\s+[a-zA-Z0-9._\-]+|(?:key|token)=[a-zA-Z0-9._\-]+)",
    )
    .expect("test fixture must compile or produce the expected match");
    let mixed = regex::Regex::new(r"(?i)(alpha-[a-z]{3,}|BETA_TOKEN=[a-z]+|gamma\s+[a-z]{2,})")
        .expect("test fixture must compile or produce the expected match");
    // Tails cross 64-byte windows and 128-byte scan blocks, and gaps of about
    // 64 bytes move the scan between its dense and sparse phases.
    let long_tail = "a".repeat(70);
    let block_tail = "Z".repeat(130);
    let gaps = ["x".repeat(63), "x".repeat(64), "x".repeat(65)];
    let mut pieces = vec![
        "Bearer",
        "BEARER\t",
        "bearer  ",
        "token=",
        "KEY=",
        "sk-",
        "Sk_LiVe_",
        "sk-ABCDEFGH",
        "s",
        "k",
        "t",
        "b",
        "g",
        " ",
        "-",
        ".",
        "gamma ",
        "ALPHA-",
        "beta_token=",
    ];
    pieces.extend([long_tail.as_str(), block_tail.as_str()]);
    pieces.extend(gaps.iter().map(String::as_str));
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    for round in 0..400 {
        let mut haystack = String::new();
        for _ in 0..=round % 48 {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            haystack.push_str(pieces[(state >> 33) as usize % pieces.len()]);
        }
        assert_eq!(
            FoldedCredentials.count(&haystack),
            credentials.find_iter(&haystack).count(),
            "{haystack:?}"
        );
        assert_eq!(
            MixedPrefixes.count(&haystack),
            mixed.find_iter(&haystack).count(),
            "{haystack:?}"
        );
    }
}

#[test]
fn large_mixed_prefix_set_matches_reference() {
    let valid = format!(
        "x sk-{} y api-key-{} z AKIA{}",
        "a".repeat(20),
        "b".repeat(16),
        "C".repeat(16)
    );
    let reference = regex::Regex::new(
        r"(?:sk-[a-zA-Z0-9_\-\^=]{20,}|api-key-[a-zA-Z0-9_\-]{16,}|AIza[0-9A-Za-z\-_]{35}|ghp_[0-9A-Za-z]{36}|github_pat_[0-9A-Za-z_]{22,}|glpat-[0-9A-Za-z\-_]{20,}|hf_[0-9A-Za-z]{34}|eyJ[a-zA-Z0-9_\-]{20,}\.[a-zA-Z0-9_\-]{20,}\.[a-zA-Z0-9_\-]{20,}|AKIA[0-9A-Z]{16}|Bearer\s+[A-Za-z0-9_\-\\.=]{20,})",
    )
    .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        ApiCredentials.count(&valid),
        reference.find_iter(&valid).count()
    );
}

#[test]
fn multi_prefix_count_is_structural() {
    let pattern = r"(?i)(alpha-[a-z]{3,}|BETA_TOKEN=[a-z]+|gamma\s+[a-z]{2,})";
    let haystack = "ALPHA-one beta_token=TWO Gamma three nope";
    assert_eq!(
        MixedPrefixes.count(haystack),
        reference_count(pattern, haystack)
    );
}
