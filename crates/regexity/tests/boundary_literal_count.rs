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

fn assert_count_parity(regex: &impl Regex<str>, pattern: &str, haystacks: &[&str]) {
    let reference = regex::Regex::new(pattern).unwrap();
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

    let captures = Audio.captures("AAC2.0").unwrap();
    assert_eq!(captures.get(0).unwrap().as_str(), "AAC2.0");
    assert_eq!(captures.get(1).unwrap().as_str(), "AAC2.0");
    assert_eq!(captures.get(2).unwrap().as_str(), "AAC2.0");
}

#[test]
fn expanded_memory_verbs_preserve_boundaries_and_find_priority() {
    const PATTERN: &str = r"\b(?:predict|perceive|memori[sz]e|remember|see|visual|visibility|receive|understand|navigate|know|locate|feel|expect)\b";
    let reference = regex::Regex::new(PATTERN).unwrap();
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
