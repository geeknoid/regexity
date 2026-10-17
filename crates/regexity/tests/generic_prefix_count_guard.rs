//! Differential regression coverage for rejection-only DFA prefix guards.

use regexity::{Regex, regex};

#[macro_use]
#[path = "support/prefix_guard_expression.rs"]
mod expression;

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
    ConcurrentGuarded,
    r"(prefix-one.*[ab].*c|prefix-two.*[xy].*z|prong-three.*[uv].*w)",
    dialect = Rust,
    force_operation = CountDfa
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
fn concurrent_first_use_keeps_count_and_span_results_independent() {
    let reference =
        regex::Regex::new(r"(prefix-one.*[ab].*c|prefix-two.*[xy].*z|prong-three.*[uv].*w)")
            .expect("oracle");
    let exact = regex::Regex::new(EXPRESSION_ONE).expect("exact oracle");
    std::thread::scope(|scope| {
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
