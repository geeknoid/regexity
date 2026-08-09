#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    Lateral,
    r"\b(?:no lateral|lateral (?:level )?traversal|escape sideways|no lateral movement|sideways)\b",
    dialect = Python
);
regex!(
    Audio,
    r"(?i)\b((MP3|DD5\.?1|Dual[\- ]Audio|LiNE|DTS|AAC[.-]LC|AAC(?:\.?2\.0)?|AC3(?:\.5\.1)?))\b",
    dialect = Go
);
regex!(Priority, r"\b(?:foo|foobar)\b");
regex!(
    MemoryVerbs,
    r"\b(?:predict|perceive|memori[sz]e|remember|see|visual|visibility|receive|understand|navigate|know|locate|feel|expect)\b",
    dialect = Python
);
regex!(FoldedWs, r"(?i)\b((WS))\b", dialect = Rust);
regex!(FoldedWsInterior, r"(?i)\B((WS))\B", dialect = Rust);
regex!(Folded3d, r"(?i)\b((3D))\b", dialect = Rust);
regex!(FoldedQk, r"(?i)\b((QK))\b", dialect = Rust);
regex!(Folded7h, r"(?i)\b((7H))\b", dialect = Rust);
regex!(FoldedUnderscoreS, r"(?i)\b((_S))\b", dialect = Rust);
regex!(FoldedSk, r"(?i)\b((SK))\b", dialect = Rust);

fn assert_count_parity(regex: &impl Regex<str>, pattern: &str, haystacks: &[&str]) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for haystack in haystacks {
        assert_eq!(
            regex.count(haystack),
            reference.find_iter(haystack).count(),
            "{pattern:?} on {haystack:?}"
        );
    }
}

#[test]
fn boundary_wrapped_literal_alternations_count_with_reference_semantics() {
    assert_count_parity(
        &Lateral,
        r"\b(?:no lateral|lateral (?:level )?traversal|escape sideways|no lateral movement|sideways)\b",
        &[
            "",
            "sideways",
            "asideways",
            "no lateral movement; lateral level traversal",
            "é sideways 世界",
            "sideways_sideways",
            "escape sideways no lateral",
        ],
    );
    assert_count_parity(
        &Audio,
        r"(?i)\b((MP3|DD5\.?1|Dual[\- ]Audio|LiNE|DTS|AAC[.-]LC|AAC(?:\.?2\.0)?|AC3(?:\.5\.1)?))\b",
        &[
            "",
            "MP3 AAC AAC2.0 AC3.5.1",
            "dual-audio Dual Audio line DTS",
            "xMP3 MP3x",
            "éMP3 MP3世界",
            "aac-lc aac.lc dd51 dd5.1",
            "ſts DTS",
        ],
    );
    assert_count_parity(
        &Priority,
        r"\b(?:foo|foobar)\b",
        &["", "foo", "foobar", "foobar foo", "xfoobar", "foobarfoo"],
    );
}

#[test]
fn audio_boundaries_remain_linear_on_dense_candidates() {
    let mut dense = "a".repeat(65_536);
    dense.push_str(" MP3 AAC AAC2.0 AC3.5.1 ");
    dense.push_str(&"aac".repeat(8_192));
    dense.push_str(" DTS dtſ ");
    assert_count_parity(
        &Audio,
        r"(?i)\b((MP3|DD5\.?1|Dual[\- ]Audio|LiNE|DTS|AAC[.-]LC|AAC(?:\.?2\.0)?|AC3(?:\.5\.1)?))\b",
        &[&dense],
    );
}

#[test]
fn audio_tokens_preserve_priority_captures_and_unicode_boundaries() {
    const PATTERN: &str =
        r"(?i)\b((MP3|DD5\.?1|Dual[\- ]Audio|LiNE|DTS|AAC[.-]LC|AAC(?:\.?2\.0)?|AC3(?:\.5\.1)?))\b";
    for token in [
        "MP3",
        "AAC",
        "AAC2.0",
        "AAC.2.0",
        "AAC-LC",
        "AAC.LC",
        "AC3",
        "AC3.5.1",
        "DD51",
        "DD5.1",
        "Dual-Audio",
        "Dual Audio",
        "LiNE",
        "DTS",
    ] {
        assert_count_parity(&Audio, PATTERN, &[token]);
    }

    assert_count_parity(
        &Audio,
        PATTERN,
        &[
            "AAC AAC2.0 AAC.2.0 AAC-LC AAC.LC",
            "AC3 AC3.5.1 DD51 DD5.1 Dual-Audio Dual Audio",
            "ſTS dtſ DTS",
            "éMP3 MP3é 世界AAC AAC世界",
            "_MP3 MP3_ xAAC2.0 AAC2.0x",
        ],
    );

    let captures = Audio
        .captures("AAC2.0")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures
            .get(0)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "AAC2.0"
    );
    assert_eq!(
        captures
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "AAC2.0"
    );
    assert_eq!(
        captures
            .get(2)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "AAC2.0"
    );
}

#[test]
fn expanded_memory_verbs_preserve_boundaries_and_find_priority() {
    const PATTERN: &str = r"\b(?:predict|perceive|memori[sz]e|remember|see|visual|visibility|receive|understand|navigate|know|locate|feel|expect)\b";
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    for haystack in [
        "memorise memorize",
        "predict perceive remember see visual visibility",
        "receive understand navigate know locate feel expect",
        "memorize_memorise xpredict predictx",
        "émemorise memoriseé 世界memorize memorize世界",
        "visibility visual",
        &format!(
            "{} memorise memorize expect",
            "predictx perceive_ memoryze memoriſe rememberx seeing visuality ".repeat(2_048)
        ),
    ] {
        assert_eq!(
            MemoryVerbs.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
        assert_eq!(
            MemoryVerbs.find(haystack).map(|matched| matched.range()),
            reference.find(haystack).map(|matched| matched.range()),
            "{haystack:?}"
        );
    }
}

#[test]
fn folded_boundary_pairs_preserve_unicode_widths_boundaries_and_captures() {
    #[expect(
        clippy::needless_pass_by_value,
        reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
    )]
    fn check<R: Regex<str>>(matcher: R, pattern: &str, samples: &[String]) {
        let reference = regex::Regex::new(pattern)
            .expect("test fixture must compile or produce the expected match");
        for haystack in samples {
            assert_eq!(
                matcher.count(haystack),
                reference.find_iter(haystack).count(),
                "{pattern:?} on {haystack:?}"
            );
            assert_eq!(
                matcher
                    .find_iter(haystack)
                    .map(|matched| matched.range())
                    .collect::<Vec<_>>(),
                reference
                    .find_iter(haystack)
                    .map(|matched| matched.range())
                    .collect::<Vec<_>>(),
                "{pattern:?} on {haystack:?}"
            );
            for offset in haystack
                .char_indices()
                .map(|(at, _)| at)
                .chain([haystack.len()])
            {
                let ours = matcher.captures_at(haystack, offset);
                let theirs = reference.captures_at(haystack, offset);
                for group in 0..matcher.captures_len() {
                    assert_eq!(
                        ours.as_ref()
                            .and_then(|captures| captures.get(group))
                            .map(|matched| matched.range()),
                        theirs
                            .as_ref()
                            .and_then(|captures| captures.get(group))
                            .map(|matched| matched.range()),
                        "{pattern:?} on {haystack:?}, offset {offset}, group {group}"
                    );
                }
            }
        }
        let dense = format!(
            "{} WS W\u{17f} 3D Q\u{212a} 7H _\u{17f} \u{17f}\u{212a}",
            "w3q_".repeat(16_384)
        );
        assert_eq!(
            matcher.count(&dense),
            reference.find_iter(&dense).count(),
            "{pattern:?} on dense candidates"
        );
    }

    let mut samples = [
        "",
        "w",
        "3",
        "q",
        "_",
        "ws wS Ws WS w\u{17f} W\u{17f}",
        "3d 3D 7h 7H",
        "qk qK Qk QK q\u{212a} Q\u{212a}",
        "_s _S _\u{17f}",
        "sk sK Sk SK \u{17f}k \u{17f}\u{212a}",
        "w\u{17f}w\u{17f} q\u{212a}qK 3d3D _s_s",
        "w\u{17f}--w\u{17f};q\u{212a}/QK;3d,3D",
        "xWS WSx _WS WS_ 73D 3D7 qK_ _7H",
        "xwsx xw\u{17f}x WSwsWS",
        "\u{e9}WS WS\u{e9} \u{4e16}\u{754c}3D 3D\u{4e16}\u{754c}",
        "\u{301}WS WS\u{301} QK\u{200c} 7H\u{200d}",
        "w\u{131} w\u{212a} 3\u{17f} 3\u{212a}",
        "w\u{142} w\u{17e} q\u{200d} q\u{2103} q\u{212b}",
        "wa wb wc wd we wf w\u{142} ws W\u{17f} 3a 3b 3c 3e 3f 3g 3D qa qb qc qd qe qf q\u{212b} Q\u{212a} 7a 7b 7c 7d 7e 7f 7H _a _b _c _d _e _f _\u{17f}",
        "\u{1f600}WS W\u{17f}\u{1f600} Q\u{212a}",
    ]
    .map(str::to_owned)
    .to_vec();
    for padding in [0, 1, 7, 15, 16, 31, 32, 63, 64, 127, 128, 255, 256, 511] {
        samples.push(format!(
            "{}WS W\u{17f} 3D Q\u{212a} 7H _\u{17f}",
            ".".repeat(padding)
        ));
        samples.push(format!(
            "wa 3a qa 7a _a {}WS W\u{17f} 3D Q\u{212a} 7H _\u{17f}",
            ".".repeat(padding)
        ));
    }
    check(FoldedWs, r"(?i)\b((WS))\b", &samples);
    check(FoldedWsInterior, r"(?i)\B((WS))\B", &samples);
    check(Folded3d, r"(?i)\b((3D))\b", &samples);
    check(FoldedQk, r"(?i)\b((QK))\b", &samples);
    check(Folded7h, r"(?i)\b((7H))\b", &samples);
    check(FoldedUnderscoreS, r"(?i)\b((_S))\b", &samples);
    check(FoldedSk, r"(?i)\b((SK))\b", &samples);
}

#[test]
fn folded_boundary_pairs_scan_candidates_across_vector_and_tail_edges() {
    fn check<const FIRST: u8, const SECOND: u8, const HIGH: bool>() {
        for padding in 0..160 {
            let mut bytes = vec![b'!'; padding];
            bytes.extend_from_slice(&[
                FIRST,
                SECOND,
                b'!',
                FIRST,
                0xff,
                b'!',
                FIRST,
                SECOND.to_ascii_lowercase(),
                b'!',
                FIRST.to_ascii_lowercase(),
                SECOND,
                b'!',
                FIRST,
                0,
                FIRST ^ 32,
                SECOND,
                b'!',
                FIRST,
                SECOND ^ 32,
            ]);
            for from in 0..=bytes.len() + 1 {
                let expected = bytes.get(from..).and_then(|tail| {
                    tail.windows(2)
                        .position(|pair| {
                            pair[0].eq_ignore_ascii_case(&FIRST)
                                && (pair[1].eq_ignore_ascii_case(&SECOND)
                                    || (HIGH && !pair[1].is_ascii()))
                        })
                        .map(|at| from + at)
                });
                assert_eq!(
                    regexity::_private::find_folded_ascii_pair::<FIRST, SECOND, HIGH>(&bytes, from),
                    expected,
                    "padding={padding}, from={from}"
                );
            }
        }
        assert_eq!(
            regexity::_private::find_folded_ascii_pair::<FIRST, SECOND, HIGH>(&[], usize::MAX),
            None
        );
    }
    check::<b'W', b'S', true>();
    check::<b'Q', b'K', true>();
    check::<b'_', b'S', true>();
    check::<b'3', b'D', false>();
    check::<b'7', b'-', false>();
}
