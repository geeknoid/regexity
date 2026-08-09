//! Differential regression coverage for rejection-only DFA prefix guards.

use std::thread;

use regexity::{Regex, regex};

#[macro_use]
#[path = "../../support/prefix_guard_expression.rs"]
mod expression;

regex!(
    ConditionalVersionPrefix,
    r"(?i)([A-K])( NOTICE)?\s*[;:-]?\s*(E|E\.|ED|ED\.|EDITION|EDITION-|-)?\s*([2-8](\.\d)*)[)]?",
    dialect = Rust
);
regex!(
    AnchoredRunAlternative,
    r"example\.org/a/|sample\.net/b/|^[^:]+(/|$)",
    dialect = Rust
);

#[test]
fn conditional_prefixes_preserve_short_accepts_unicode_and_truncated_versions() {
    let reference = regex::Regex::new(
        r"(?i)([A-K])( NOTICE)?\s*[;:-]?\s*(E|E\.|ED|ED\.|EDITION|EDITION-|-)?\s*([2-8](\.\d)*)[)]?",
    )
    .expect("test fixture must compile or produce the expected match");
    for padding in [0, 1, 16, 63, 255, 256, 512, 1024, 4096] {
        for case in [
            "",
            "A2",
            "K8",
            "A-2",
            "A--2",
            "A E2",
            "A E.2",
            "A ED.2.٣)",
            "A NOTICE2",
            "A\u{2003}E2",
            "A\u{85}2",
            "A-\u{2028}2",
            "A-K",
            "[A-K]",
            "A-",
            "A E",
            "A NOTICE",
            "A NOTICE-2",
            "A2B3",
            "A2.3B4)",
            "A2A-3",
            "A9",
            "L2",
            "A١",
            "A2.𝟙",
            "\u{212a}2",
        ] {
            let text = format!("{}{}", "!".repeat(padding), case);
            assert_eq!(
                ConditionalVersionPrefix.count(&text),
                reference.find_iter(&text).count(),
                "padding={padding}, text={text:?}"
            );
        }
    }
}

#[test]
fn anchored_alternative_simplification_keeps_earlier_literals_and_unicode_widths() {
    let reference = regex::Regex::new(r"example\.org/a/|sample\.net/b/|^[^:]+(/|$)")
        .expect("test fixture must compile or produce the expected match");
    for text in [
        "",
        "project/file.name",
        ":project",
        "project:file/",
        "/:bad",
        "//:tail",
        "界/:tail",
        "界:tail/",
        "water\nline",
        "a:sample.net/b/",
        "x/:sample.net/b/ example.org/a/",
        "example.org/a/ sample.net/b/",
        "example\\.org/a/|sample\\.net/b/|^[^:]+(/|$)",
    ] {
        for trailing in [0, 63, 64, 65, 256] {
            let text = format!("{text}{}", "!".repeat(trailing));
            assert_eq!(
                AnchoredRunAlternative.count(&text),
                reference.find_iter(&text).count(),
                "{text:?}"
            );
        }
    }
}

regex!(
    SharedPrefixCps,
    r"\d?y?N?VID-?[S68](?:[ ._]|$)",
    dialect = Rust
);
regex!(
    SharedPrefixDfa,
    r"(?i)[#%](?:render|reload(?:-now|-later)?|open|close|start|stop|step|skip|jump|select|unselect|toggle|move|copy|paste|cut|undo|redo|find|replace|edit|erase|clear|reset|refresh|run|wait|pause|resume|finish|abort|cancel|notify|confirm|accept|reject|submit|apply|save|load|print|export|import|transform|change|update|append|prepend|insert|delete|filter|sort|merge|split|join|expand|collapse|show|hide|focus|blur|enable|disable|lock|unlock)",
    dialect = Rust
);
regex!(
    CheapAlternativePresence,
    r"([b-gB-G1-7]{8,}|[^~]+\.[^~]{3,}|[m-n][A-Z0-9]{6,}(?:SEED|BRANCH)|[^~]+@private)",
    dialect = Rust
);

#[expect(
    clippy::type_complexity,
    reason = "the test matrix records optional match spans and their capture or callback data explicitly"
)]
#[test]
fn reused_prefix_candidates_preserve_context_offsets_and_nonoverlap() {
    let cases: [(&str, fn(&str) -> usize, &[&str]); 2] = [
        (
            r"\d?y?N?VID-?[S68](?:[ ._]|$)",
            |text| SharedPrefixCps.count(text),
            &[
                "",
                "VIDS",
                "7yNVID-6 ",
                "VID-?",
                "界VIDS ",
                "🙂7yNVID8.",
                "VIDSVID6 ",
                "VIDS VIDS",
                "١yNVIDS ",
                "xVID6_yNVID-8.",
            ],
        ),
        (
            r"(?i)[#%](?:render|reload(?:-now|-later)?|open|close|start|stop|step|skip|jump|select|unselect|toggle|move|copy|paste|cut|undo|redo|find|replace|edit|erase|clear|reset|refresh|run|wait|pause|resume|finish|abort|cancel|notify|confirm|accept|reject|submit|apply|save|load|print|export|import|transform|change|update|append|prepend|insert|delete|filter|sort|merge|split|join|expand|collapse|show|hide|focus|blur|enable|disable|lock|unlock)",
            |text| SharedPrefixDfa.count(text),
            &[
                "",
                "#run",
                "%UNDO",
                "x#render%open",
                "#reload-now#reload-later",
                "#rel%stop",
                "#loc\u{212a}%\u{17f}top",
                "#reload-nowhere",
                "#run#run",
                "#unselectselect#select",
                "#unlock%lock#bLuR",
            ],
        ),
    ];
    for (pattern, count, cases) in cases {
        let reference = regex::Regex::new(pattern)
            .expect("test fixture must compile or produce the expected match");
        for padding in [0, 15, 32, 63, 256, 4096] {
            for case in cases {
                let text = format!("界{}{}", "!".repeat(padding), case);
                assert_eq!(
                    count(&text),
                    reference.find_iter(&text).count(),
                    "padding={padding}, pattern={pattern}, text={text:?}"
                );
            }
        }
    }
}

#[test]
fn alternative_presence_order_does_not_change_match_priority() {
    let reference = regex::Regex::new(
        r"([b-gB-G1-7]{8,}|[^~]+\.[^~]{3,}|[m-n][A-Z0-9]{6,}(?:SEED|BRANCH)|[^~]+@private)",
    )
    .expect("test fixture must compile or produce the expected match");
    for text in [
        "",
        "bbbbbbbbbbbb.name cccccccc",
        "bbbbbbbb",
        "m123456SEED",
        "nABCDEFBRANCH",
        "user@private",
        "界.水水水",
        "invalid~~bbbbbbbb.name~~user@private",
        "[b-gB-G1-7]{8,}|[^~]+\\.[^~]{3,}",
    ] {
        assert_eq!(
            CheapAlternativePresence.count(text),
            reference.find_iter(text).count(),
            "{text:?}"
        );
    }
}

regex!(
    ShortIdentifierContext,
    r"(^|[^/])<Q[G-N2-8]+>",
    dialect = Rust
);

#[test]
fn short_literal_context_rejects_notation_but_accepts_late_identifiers() {
    let reference = regex::Regex::new(r"(^|[^/])<Q[G-N2-8]+>")
        .expect("test fixture must compile or produce the expected match");
    for haystack in [
        "",
        r"(^|[^/])<Q[G-N2-8]+>",
        "<QG>",
        "<Q27>",
        "/<QG>",
        "x<QG> y<QN2>",
        "\u{2003}<QG>",
        "prefix <Q[invalid]>\u{2003}<QH2>",
        "<QG><QN>",
        "<QG>\n<QN>",
        "<QG",
    ] {
        assert_eq!(
            ShortIdentifierContext.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}

regex!(
    Natural,
    r"(?:prefix-one[0-9]+|prefix-two[a-z]+)",
    dialect = Rust
);
regex!(
    Forced,
    r"(?:prefix-one[0-9]+|prefix-two[a-z]+)",
    dialect = Rust,
    force_operation = CountDfa
);
regex!(
    Begin,
    r"\A(?:prefix-one[0-9]+|prefix-two[a-z]+)",
    dialect = Rust,
    force_operation = CountDfa
);
regex!(
    End,
    r"(?:prefix-one[0-9]+|prefix-two[a-z]+)\z",
    dialect = Rust,
    force_operation = CountDfa
);
regex!(
    Whole,
    r"\A(?:prefix-one[0-9]+|prefix-two[a-z]+)\z",
    dialect = Rust,
    force_operation = CountDfa
);
regex!(
    Folded,
    r"(?i:prefix-one[0-9]+|prefix-two[a-z]+)",
    dialect = Rust,
    force_operation = CountDfa
);
regex!(
    ScopedFold,
    r"(?i:prefix-one)[0-9]+|prefix-two[a-z]+",
    dialect = Rust,
    force_operation = CountDfa
);
regex!(
    Nullable,
    r"(?:prefix-one[0-9]+|prefix-two[a-z]+)?",
    dialect = Rust,
    force_operation = CountDfa
);
regex!(
    Overlap,
    r"(?:prefix-one[0-9]+|prefix-one[0-9]+[a-z]+|prefix-two[a-z]+)",
    dialect = Rust,
    force_operation = CountDfa
);
regex!(
    Guarded,
    r"(prefix-one.*[ab].*c|prefix-two.*[xy].*z|prong-three.*[uv].*w)",
    dialect = Rust,
    force_operation = CountDfa
);
regex!(
    HintedPrefix,
    r#"\["(alpha|alpha_beta|gamma\.delta)",\d,"([^"]+?)""#,
    dialect = Rust
);
regex!(
    ConcurrentGuarded,
    r"(prefix-one.*[ab].*c|prefix-two.*[xy].*z|prong-three.*[uv].*w)",
    dialect = Rust,
    force_operation = CountDfa
);
regex!(
    BoundedPairs,
    r"((?:[a-c]{1,3}~){3}[0-9]+|(?:[d-f]{1,5}~){2,3}[A-F]+)",
    dialect = Rust,
    force_operation = CountDfa
);
regex!(
    UnicodePairs,
    r"([é🙂]{1,3}~[0-9]+|[é🙂]{2,4}~[A-F]+)",
    dialect = Rust,
    force_operation = CountDfa
);
regex!(
    UnboundedPairs,
    r"([xz]a~q[uv]*~[0-9]+|[yz]b~r[uv]*~[A-F]+)",
    dialect = Rust,
    force_operation = CountDfa
);
regex!(
    SelectiveFieldPrefix,
    r"\b(?:[A-F0-9]{2}[:_]){8}[A-F0-9]{2}\b",
    dialect = Rust
);
regex!(
    NarrowPrefixLiterals,
    r"[/%](?:artifact[/_]symbols|lib)[/%](?:Id\.)?(?<Thing>[A-Za-z0-9]+)[/%]",
    dialect = Rust
);
regex!(
    PrecedingLiteralContext,
    r#"(?:TABLE (?:UNIQUE )?KEY|TRIGGER)\s+"([^"]+)""#,
    dialect = Rust
);
regex!(ShortRequiredClasses, r"([d-y]+)([B-U])", dialect = Rust);
regex!(AbsoluteLazyPrefix, r"\A.*?;\s*", dialect = Rust);
regex!(MultilineLazyPrefix, r"(?m)^.*?;\s*", dialect = Rust);
regex!(ThroughNewlinePrefix, r"\A.*?\n;\s*", dialect = Rust);
regex!(NarrowAbsolutePrefix, r"\A[^z]*?;\s*", dialect = Rust);
regex!(
    FixedContextWidth,
    r"(mailbox|outbox)_archive_(r[0-9.]+_)?[._0-9]+\.dat",
    dialect = Rust
);
regex!(
    ClassSeamBranch,
    r"(?:^|[-: ])(q038|q0621|[0-9]{2,3}X-?[0-9]{2}T)[-: ]",
    dialect = Rust
);
regex!(
    ClassSeamMarker,
    r"(?:\s|^|\()([!?][0-9]+)(?:\s|$|\))",
    dialect = Rust
);
regex!(SparseNumericChoice, r"\b(7\d{2}|318)\b", dialect = Rust);
regex!(
    BoundedClassWitness,
    r"(?i)(^|[^[:alnum:]_-])(drift|support)([^[:alnum:]_-]|$)",
    dialect = Rust
);
regex!(
    FoldedClassWitness,
    r"(?i)(^|[^[:alnum:]_-])(lumen|lupin)([^[:alnum:]_-]|$)",
    dialect = Rust
);
regex!(
    AnchoredClassPairs,
    r"\A(?<title>.+?)[;:](?:ab|cd)[;:](?:7[4-8]|8[0-5])",
    dialect = Rust
);
regex!(
    ShortLiteralPairs,
    r"(?m)(<\{[\s\S]*?\}>)|(#!.+$)",
    dialect = Rust
);
regex!(
    BeginningPrefix,
    r"(?i)(?:^|[;:])\s*retired\b",
    dialect = Rust
);
regex!(
    MultilineBeginningPrefix,
    r"(?im)(?:^|[;:])\s*retired\b",
    dialect = Rust
);
regex!(
    OptionalBeginningPrefix,
    r"(?i)(?:^|[;:])?\s*retired\b",
    dialect = Rust
);

macro_rules! expression_matcher {
    ($pattern:literal) => {
        const EXPRESSION_ONE: &str = $pattern;
        regex!(ExpressionOne, $pattern, dialect = Rust);
        regex!(ConcurrentExpressionOne, $pattern, dialect = Rust);
    };
}
with_prefix_guard_expression!(expression_matcher);

fn compare<R: Regex>(matcher: &R, reference: &regex::Regex, text: &str) {
    let expected: Vec<_> = reference
        .find_iter(text)
        .map(|m| (m.start(), m.end()))
        .collect();
    let actual: Vec<_> = matcher
        .find_iter(text)
        .map(|m| (m.start(), m.end()))
        .collect();
    assert_eq!(matcher.count(text), expected.len(), "Count on {text:?}");
    assert_eq!(actual, expected, "Find iteration on {text:?}");
    assert_eq!(
        matcher.is_match(text),
        reference.is_match(text),
        "IsMatch on {text:?}"
    );
    assert_eq!(
        matcher.find(text).map(|m| (m.start(), m.end())),
        reference.find(text).map(|m| (m.start(), m.end())),
        "Find on {text:?}"
    );
    let actual: Vec<_> = matcher
        .captures_iter(text)
        .map(|c| {
            (0..reference.captures_len())
                .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                .collect::<Vec<_>>()
        })
        .collect();
    let expected: Vec<_> = reference
        .captures_iter(text)
        .map(|c| {
            (0..reference.captures_len())
                .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                .collect::<Vec<_>>()
        })
        .collect();
    assert_eq!(actual, expected, "Capture iteration on {text:?}");
}

fn samples() -> Vec<String> {
    let chunks = [
        "",
        "!",
        "\n",
        "\u{e9}\u{1f642}",
        "prefix-",
        "prefix-on",
        "prefix-tw",
        "prefix-one",
        "prefix-two",
        "prefix-oneX",
        "prefix-two9",
        "prefix-one123",
        "prefix-twoabc",
        "PREFIX-ONE7",
        "PREFIX-TWOxyz",
    ];
    let mut samples = Vec::new();
    for left in chunks {
        for right in chunks {
            samples.push(format!("{left}{right}"));
            samples.push(format!("{left}!{right}"));
        }
    }
    for size in [0, 1, 15, 16, 31, 32, 63, 64, 255, 256, 1024] {
        samples.push(format!(
            "{}prefix-oneX!prefix-two9",
            "prefix-on!".repeat(size)
        ));
        samples.push(format!(
            "{}\u{e9}prefix-one123!prefix-twoabc",
            "~".repeat(size)
        ));
        samples.push("prefix-one12!prefix-twoabc!".repeat(size));
        samples.push(format!(
            "{}prefix-oneac!prefix-twoxyz!prong-threeuvww",
            "prefix-one!".repeat(size)
        ));
    }
    samples
}

fn check<R: Regex>(matcher: &R, pattern: &str) {
    let reference = regex::Regex::new(pattern).expect("Rust oracle pattern");
    for text in samples() {
        compare(matcher, &reference, &text);
    }
}

#[test]
fn bounded_pair_entries_preserve_unicode_boundaries_and_late_witnesses() {
    let bounded = regex::Regex::new(BoundedPairs.as_str())
        .expect("test fixture must compile or produce the expected match");
    let unicode = regex::Regex::new(UnicodePairs.as_str())
        .expect("test fixture must compile or produce the expected match");
    let unbounded = regex::Regex::new(UnboundedPairs.as_str())
        .expect("test fixture must compile or produce the expected match");
    for padding in 0..8 {
        let prefix = format!("{}{}", "界🙂noise~[ ".repeat(64), "Z".repeat(padding));
        for suffix in ["", "abc~bc~a~12 de~f~AB", "a~[ b~[ ~0", "abc~bc~a~12~"] {
            compare(&BoundedPairs, &bounded, &format!("{prefix}{suffix}"));
        }
        for suffix in ["", "é🙂~1/é🙂🙂~AF", "🙂~界", "é🙂~12é🙂🙂~AF"] {
            compare(&UnicodePairs, &unicode, &format!("{prefix}{suffix}"));
        }
        let body = format!(
            "xa~q{}~12 yb~r{}~AF",
            "u".repeat(257 + padding),
            "v".repeat(513 + padding),
        );
        compare(&UnboundedPairs, &unbounded, &format!("{prefix}{body}"));
    }
}

#[test]
fn selective_prefix_anchors_preserve_starts_boundaries_and_nonoverlap() {
    let reference = regex::Regex::new(SelectiveFieldPrefix.as_str())
        .expect("test fixture must compile or produce the expected match");
    let valid = "A0_B1_C2_D3_E4_F5_06_17_28";
    let misses = "A0_[".repeat(128);
    for text in [
        String::new(),
        String::from("_"),
        String::from("A0_"),
        valid.to_owned(),
        format!(":{valid}"),
        format!("界{valid}"),
        format!("{valid}界"),
        format!("界🙂/{valid}"),
        format!("{valid}/{valid}"),
        format!("{misses}{valid} {valid}"),
        format!("{valid} A0_[ {valid}"),
    ] {
        compare(&SelectiveFieldPrefix, &reference, &text);
    }
    let reference = regex::Regex::new(NarrowPrefixLiterals.as_str())
        .expect("test fixture must compile or produce the expected match");
    for text in [
        "",
        NarrowPrefixLiterals.as_str(),
        "/lib/ENTRY/ %artifact_symbols%Id.VALUE%",
        "/lib/ENTRY//lib/NEXT/",
        "/lib/9VALUE/ /artifact/symbols%UPPER7/",
        "界%lib%NAME%🙂",
    ] {
        compare(&NarrowPrefixLiterals, &reference, text);
    }
}

#[test]
fn natural_and_forced_count_preserve_all_matches_after_false_prefix_candidates() {
    let pattern = r"(?:prefix-one[0-9]+|prefix-two[a-z]+)";
    check(&Natural, pattern);
    check(&Forced, pattern);
    assert_eq!(
        Forced.count("prefix-oneX!prefix-two9!prefix-one12!prefix-twoabc"),
        2
    );
}

#[test]
fn anchored_count_keeps_the_original_haystack_origin_and_end() {
    check(&Begin, r"\A(?:prefix-one[0-9]+|prefix-two[a-z]+)");
    check(&End, r"(?:prefix-one[0-9]+|prefix-two[a-z]+)\z");
    check(&Whole, r"\A(?:prefix-one[0-9]+|prefix-two[a-z]+)\z");
    assert_eq!(Begin.count("!prefix-one123"), 0);
    assert_eq!(End.count("prefix-one123!"), 0);
    assert_eq!(Whole.count("prefix-one123!prefix-twoabc"), 0);
}

#[test]
fn folded_and_nullable_controls_cannot_be_falsely_rejected() {
    check(&Folded, r"(?i:prefix-one[0-9]+|prefix-two[a-z]+)");
    check(&ScopedFold, r"(?i:prefix-one)[0-9]+|prefix-two[a-z]+");
    check(&Nullable, r"(?:prefix-one[0-9]+|prefix-two[a-z]+)?");
    assert_eq!(Folded.count("PREFIX-ONE7!PREFIX-TWOxyz"), 2);
    assert_eq!(ScopedFold.count("PREFIX-ONE7"), 1);
    assert_eq!(Nullable.count(""), 1);
}

#[test]
fn overlapping_branches_keep_leftmost_first_and_greedy_end_preference() {
    check(
        &Overlap,
        r"(?:prefix-one[0-9]+|prefix-one[0-9]+[a-z]+|prefix-two[a-z]+)",
    );
    assert_eq!(
        Overlap.find("prefix-one123abc").expect("match").as_str(),
        "prefix-one123"
    );
}

#[test]
fn actual_guarded_dfa_route_preserves_restarts_greedy_ends_and_captures() {
    let pattern = r"(prefix-one.*[ab].*c|prefix-two.*[xy].*z|prong-three.*[uv].*w)";
    check(&Guarded, pattern);
    let reference = regex::Regex::new(pattern).expect("oracle");
    for text in [
        "prefix-one!prefix-two!prong-three!",
        "prefix-one!prefix-oneac",
        "prefix-two!prefix-twoxyz",
        "prong-three!prong-threeuvww",
        "prefix-oneac\nprefix-twoxyz\nprong-threeuvww",
        "\u{e9}prefix-oneac\u{1f642}prefix-onebc",
        "prefix-onea\u{e9}c\nprefix-twox\u{1f642}z",
    ] {
        compare(&Guarded, &reference, text);
    }
    assert_eq!(
        Guarded.count("prefix-oneac\nprefix-twoxyz\nprong-threeuvww"),
        3
    );
}

#[test]
fn count_prefix_hint_from_the_rarest_required_byte_keeps_every_match() {
    let pattern = r#"\["(alpha|alpha_beta|gamma\.delta)",\d,"([^"]+?)""#;
    let reference = regex::Regex::new(pattern).expect("oracle");
    let item = r#"["alpha_beta",7,"secret"]"#;
    for text in [
        String::new(),
        item.to_owned(),
        format!("\"{item}"),
        format!("x\"y{item}"),
        format!("[[\"{item}"),
        r#"["alpha",1,""]["gamma.delta",2,"v"]"#.to_owned(),
        format!("{}{item}", "!\"".repeat(40)),
        format!("{}{item}!{item}", "~".repeat(300)),
        format!("{item}{}", "\"".repeat(300)),
        r#"["alpha",x,"v"]"#.to_owned(),
    ] {
        compare(&HintedPrefix, &reference, &text);
    }
}

#[test]
fn exact_expression_one_retains_literal_whitespace_semantics() {
    let reference = regex::Regex::new(EXPRESSION_ONE).expect("exact Rust oracle");
    assert!(!reference.is_match("#123 rgb(1,2,3) 123"));
    let positive = concat!(
        " # Match numbers\n",
        "                    \n",
        "                        -12.5e+2  # Floats or scientific notation\n",
        "                    \n",
        "                ",
    );
    assert_eq!(reference.find_iter(positive).count(), 1);
    let color = concat!(
        "\n                    # Match colors\n                    ",
        "AliceBlue # X11 named colors e.g., AliceBlue, limegreen\n",
        "    \n                    \n                    ",
    );
    assert_eq!(reference.find_iter(color).count(), 1);
    for text in [
        String::new(),
        EXPRESSION_ONE.to_owned(),
        "rgb(1,2,3) #abcdef 123".to_owned(),
        format!("{}\u{e9}{}", "prefix-on!".repeat(128), EXPRESSION_ONE),
        positive.to_owned(),
        format!("{positive}!{positive}"),
        color.to_owned(),
        format!("{color}!{positive}!{color}"),
        format!(" # Match numbers\n!{positive}"),
        format!("\n                    # Match colors\n!{color}"),
    ] {
        compare(&ExpressionOne, &reference, &text);
    }
}

#[test]
fn preceding_literal_contexts_keep_late_witnesses_and_unicode_separators() {
    let reference =
        regex::Regex::new(r#"(?:TABLE (?:UNIQUE )?KEY|TRIGGER)\s+"([^"]+)""#).expect("oracle");
    for padding in [0, 1, 15, 16, 31, 32, 33, 255, 256, 257, 4096] {
        for item in [
            r#"(?:TABLE (?:UNIQUE )?KEY|TRIGGER)\s+"([^"]+)""#,
            r#"TRIGGER "ready""#,
            r#"TABLE KEY "one" TABLE UNIQUE KEY "two""#,
            r#"TRIGGER"missing" TABLE KEY "late""#,
            "\"false\" TRIGGER\u{2003}\"界🙂\"",
            "TABLE KEY\n\"line\nvalue\"",
            r#"TRIGGER "" TABLE KEY"missing""#,
        ] {
            compare(
                &PrecedingLiteralContext,
                &reference,
                &format!("{}{item}", "!".repeat(padding)),
            );
        }
    }
}

#[test]
fn static_short_class_proofs_preserve_seams_and_scanner_boundaries() {
    let reference = regex::Regex::new(r"([d-y]+)([B-U])").expect("oracle");
    for padding in [0, 1, 7, 8, 15, 16, 31, 32, 33, 255, 256, 257] {
        for item in ["", "gm", "RW", "gR", "gmUU", "gRjS", "界mU🙂gR", "g!R"] {
            compare(
                &ShortRequiredClasses,
                &reference,
                &format!("{}{item}", "!".repeat(padding)),
            );
        }
    }
}

#[test]
fn beginning_sensitive_prefixes_preserve_empty_paths_and_multiline_starts() {
    let absolute = regex::Regex::new(BeginningPrefix.as_str()).expect("beginning prefix oracle");
    let multiline =
        regex::Regex::new(MultilineBeginningPrefix.as_str()).expect("multiline prefix oracle");
    let optional =
        regex::Regex::new(OptionalBeginningPrefix.as_str()).expect("optional prefix oracle");
    for padding in [0, 1, 15, 16, 31, 32, 63, 255, 256, 257, 4096] {
        for item in [
            "",
            BeginningPrefix.as_str(),
            "retired",
            "RETIRED;",
            " \tRetired",
            "; retired",
            ":retired retired",
            "xretired",
            "x retired",
            "x\nretired",
            "retired;retired",
            "界retired🙂;Retired",
            ":\u{2003}retired",
            ";\nretired",
            "retiredx :retired",
        ] {
            let text = format!("{}{item}", "!".repeat(padding));
            compare(&BeginningPrefix, &absolute, &text);
            compare(&MultilineBeginningPrefix, &multiline, &text);
            compare(&OptionalBeginningPrefix, &optional, &text);
        }
    }
}

#[test]
fn bounded_raw_class_witnesses_keep_consumed_separators_and_utf8_prefixes() {
    let reference = regex::Regex::new(BoundedClassWitness.as_str()).expect("class witness oracle");
    for padding in [0, 1, 7, 15, 16, 31, 32, 63, 255, 256, 257, 4096] {
        for item in [
            "",
            BoundedClassWitness.as_str(),
            "drift",
            "support",
            "(DrIfT)",
            "ſupport",
            "界ſupport🙂",
            "界drift🙂support界",
            "drift support",
            "drift  support",
            "drifting _support support_",
            "d r i f t s u p p o r t",
            "f V P (drift) !SUPPORT!",
        ] {
            compare(
                &BoundedClassWitness,
                &reference,
                &format!("{}{item}", "界!".repeat(padding)),
            );
        }
    }
}

#[test]
fn two_member_class_witnesses_preserve_unicode_prefixes_and_consumed_separators() {
    let reference = regex::Regex::new(FoldedClassWitness.as_str())
        .expect("test fixture must compile or produce the expected match");
    for padding in [0, 1, 15, 16, 31, 32, 63, 256] {
        for item in [
            "",
            FoldedClassWitness.as_str(),
            "lumen",
            ";LUPIN",
            "lumen:lupin",
            "lumen  lupin",
            "lumen_lupin",
            ":lum:;lumen",
            "界:lUmEn🙂;lUpIn",
        ] {
            compare(
                &FoldedClassWitness,
                &reference,
                &format!("{}{item}", "界!".repeat(padding)),
            );
        }
    }
}

#[test]
fn anchored_pair_probes_keep_newline_limits_and_unicode_titles() {
    let reference = regex::Regex::new(AnchoredClassPairs.as_str())
        .expect("test fixture must compile or produce the expected match");
    for padding in [0, 1, 15, 16, 31, 32, 63, 128, 256, 4096] {
        for item in [
            "",
            AnchoredClassPairs.as_str(),
            "x;ab;74",
            "x:cd:85",
            "界;ab:78",
            "x;ab:86",
            "x;ab;74\nx:cd:85",
            "x;ab;\n74",
            "x\n;ab;74",
            "\nx;ab;74",
            "x;ab;74x:cd:85",
        ] {
            compare(
                &AnchoredClassPairs,
                &reference,
                &format!("{}{item}", "界!".repeat(padding)),
            );
        }
    }
}

#[test]
fn short_literal_pair_entries_preserve_branch_validation_and_nonoverlap() {
    let reference = regex::Regex::new(ShortLiteralPairs.as_str())
        .expect("test fixture must compile or produce the expected match");
    for padding in [0, 1, 15, 16, 31, 32, 63, 64, 256, 4096] {
        for item in [
            "",
            ShortLiteralPairs.as_str(),
            "<{}>",
            "<{a\nb}>",
            "#!",
            "#!line\n#!next",
            "<!not a match#{",
            "<!<{yes}>#{#!line",
            "<{#!one}><{#!two}>#!three",
            "界<{🙂}>界#!界",
            "<{unfinished #!line\n<{done}>",
        ] {
            compare(
                &ShortLiteralPairs,
                &reference,
                &format!("{}{item}", "!".repeat(padding)),
            );
        }
    }
}

#[test]
fn verified_boundary_prefix_count_keeps_full_input_and_unicode_digit_validation() {
    let reference = regex::Regex::new(SparseNumericChoice.as_str()).expect("numeric choice oracle");
    for padding in [0, 1, 15, 16, 31, 32, 63, 255, 256, 257, 4096] {
        for item in [
            "",
            SparseNumericChoice.as_str(),
            "712",
            "318",
            "712 318 777",
            "7١٢ 7१२ 7𝟘𝟙",
            "界712 318界",
            "a712 318b _712 318_",
            "712318 7318 3187",
            "7xx 318x 7x2 x318 777",
            "(712)!318!界(7١٢)🙂",
        ] {
            compare(
                &SparseNumericChoice,
                &reference,
                &format!("{}{item}", "!".repeat(padding)),
            );
        }
    }
}

#[test]
fn mandatory_class_seams_keep_late_witnesses_and_scalar_boundaries() {
    let branch = regex::Regex::new(ClassSeamBranch.as_str()).expect("branch seam oracle");
    let marker = regex::Regex::new(ClassSeamMarker.as_str()).expect("marker seam oracle");
    for padding in [0, 1, 15, 16, 31, 32, 63, 127, 255, 256, 257] {
        for item in [
            "",
            ClassSeamBranch.as_str(),
            ClassSeamMarker.as_str(),
            "q038:",
            "-q0621 q038:",
            ":12X-34T ",
            "-123X45T: -q038:",
            "(?123)",
            " !0 ",
            "(?123) (?456)",
            "?x 123 !x 456 (?789)",
            "q038x :12X34T! -q0621 ",
            "界(?123)🙂 (?456)",
            "\u{2003}!123\u{2003}",
            "(?١٢٣) (!123)",
        ] {
            let text = format!("{}{item}", "界!".repeat(padding));
            compare(&ClassSeamBranch, &branch, &text);
            compare(&ClassSeamMarker, &marker, &text);
        }
    }
}

#[test]
fn fixed_context_widths_preserve_both_neighbors_and_late_valid_witnesses() {
    let reference = regex::Regex::new(FixedContextWidth.as_str()).expect("context-width oracle");
    for padding in [0, 1, 15, 16, 31, 32, 63, 255, 256, 257, 4096] {
        for item in [
            "",
            FixedContextWidth.as_str(),
            "mailbox_archive_1.dat",
            "outbox_archive_r1.2_01.dat",
            "mailbox_archive_.dat",
            "outbox_archive_x1.dat",
            "mailbox_archive_1xdat",
            "_archive_1.dat",
            "mailbox_archive_",
            "mailbox_archive",
            "_archive_x _archive_1.dat outbox_archive_2.dat",
            "mailbox_archive_1.dat outbox_archive_r2_03.dat",
            "界mailbox_archive_1.dat🙂outbox_archive_2.dat",
        ] {
            let text = format!("{}{item}", "界!".repeat(padding));
            compare(&FixedContextWidth, &reference, &text);
        }
    }
}

#[test]
fn absolute_start_counts_stop_at_existence_without_changing_multiline_restarts() {
    let absolute = regex::Regex::new(r"\A.*?;\s*").expect("absolute oracle");
    let multiline = regex::Regex::new(r"(?m)^.*?;\s*").expect("multiline oracle");
    let through_newline = regex::Regex::new(ThroughNewlinePrefix.as_str()).expect("newline oracle");
    let narrow = regex::Regex::new(NarrowAbsolutePrefix.as_str()).expect("narrow oracle");
    for padding in [0, 1, 15, 16, 31, 32, 255, 256, 257, 4096] {
        for item in [
            "",
            "missing",
            ";",
            "first;\nnext; \nlast;",
            "界🙂;\u{2003}ignored;later",
            "no delimiter\nsecond;",
            "\nnext;\nlast;",
            "first\r;\r\nnext;",
            "\n;",
            "first\n; \nnext;",
            "z first;",
        ] {
            let text = format!("{}{item}", "界!".repeat(padding));
            compare(&AbsoluteLazyPrefix, &absolute, &text);
            compare(&MultilineLazyPrefix, &multiline, &text);
            compare(&ThroughNewlinePrefix, &through_newline, &text);
            compare(&NarrowAbsolutePrefix, &narrow, &text);
        }
    }
}

#[test]
fn concurrent_first_use_keeps_count_and_span_results_independent() {
    let reference =
        regex::Regex::new(r"(prefix-one.*[ab].*c|prefix-two.*[xy].*z|prong-three.*[uv].*w)")
            .expect("oracle");
    let exact = regex::Regex::new(EXPRESSION_ONE).expect("exact oracle");
    thread::scope(|scope| {
        for ordinal in 0..8 {
            let reference = &reference;
            let exact = &exact;
            scope.spawn(move || {
                let text = format!(
                    "{}prefix-one!\nprefix-oneac\nprefix-twoxyz",
                    "\u{e9}".repeat(ordinal)
                );
                compare(&ConcurrentGuarded, reference, &text);
                let text = format!(
                    "{} # Match numbers\n                    \n                        42  # Floats or scientific notation\n                    \n                ",
                    "!".repeat(ordinal)
                );
                compare(&ConcurrentExpressionOne, exact, &text);
            });
        }
    });
}
