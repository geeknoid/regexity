#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::panic,
    reason = "benchmark harness"
)]

//! P8: attribute the generated Pike VM's small direct lowering against its
//! compact-table lowering and `regex`.
//!
//! The cases grow both capture-erased and tagged Thompson programs across the
//! emitter's direct/table thresholds. Every Regexity declaration forces `Nfa`,
//! and the `--plans` route verifies both the selected backend and emitted form,
//! so the measurements cannot silently become a DFA, literal scanner, one-pass
//! matcher, or CPS matcher.

use regexity::{Regex, regex};
use regexity_macros_impl::{PlanBackend, RegexBuilder};

const ITERATIONS: usize = 512;

regex!(Literal2, r"\Aab\z", force_backend = Nfa);
regex!(Alt2, r"\A(?:ab|cd)\z", force_backend = Nfa);
regex!(Alt4, r"\A(?:ab|cd|ef|gh)\z", force_backend = Nfa);
regex!(
    Alt8,
    r"\A(?:ab|cd|ef|gh|ij|kl|mn|op)\z",
    force_backend = Nfa
);
regex!(
    Alt12,
    r"\A(?:ab|cd|ef|gh|ij|kl|mn|op|qr|st|uv|wx)\z",
    force_backend = Nfa
);
regex!(TaggedLiteral, r"\A(a)b\z", force_backend = Nfa);
regex!(TaggedAlt2, r"\A((?:ab|cd))\z", force_backend = Nfa);
regex!(TaggedAlt4, r"\A((?:ab|cd|ef|gh))\z", force_backend = Nfa);
regex!(
    TaggedAlt8,
    r"\A((?:ab|cd|ef|gh|ij|kl|mn|op))\z",
    force_backend = Nfa
);
regex!(TaggedLook, r"\A((?-u:\b)[a-z]+)\z", force_backend = Nfa);
regex!(
    CompactClass,
    r"(?:[acegikmoqsuwy][bdfhjlnprtvx]){2}Z",
    force_backend = Nfa
);
regex!(
    CompactTaggedClass,
    r"((?:[acegikmoqsuwy][bdfhjlnprtvx]){2})Z",
    force_backend = Nfa
);
regex!(
    CompactEpsilon,
    r"(?:a?b?c?d?e?f?g?h?)Z",
    force_backend = Nfa
);
regex!(
    CompactTaggedEpsilon,
    r"((?:a?b?c?d?e?f?g?h?))Z",
    force_backend = Nfa
);
regex!(
    CompactAssertions,
    r"(?:(?-u:\b)|a)(?:(?-u:\b)|b)(?:(?-u:\b)|c)(?:(?-u:\b)|d)Z",
    force_backend = Nfa
);
regex!(
    CompactTaggedAssertions,
    r"((?:(?-u:\b)|a)(?:(?-u:\b)|b)(?:(?-u:\b)|c)(?:(?-u:\b)|d))Z",
    force_backend = Nfa
);
regex!(GeometricDirectErased, r"abZ", force_backend = Nfa);
regex!(GeometricDirectTagged, r"(ab)Z", force_backend = Nfa);
regex!(IdleErased, r"a+?b", force_backend = Nfa);
regex!(IdleTagged, r"(a+?)b", force_backend = Nfa);
regex!(IdleThree, r"[a-c]+?z", force_backend = Nfa);
regex!(IdleWide, r"[a-d]+?z", force_backend = Nfa);
regex!(IdleUnicode, r"\u{e9}+?z", force_backend = Nfa);
regex!(
    CompactPrefix,
    r"a(?:b?c?d?e?f?g?h?i?)z",
    force_backend = Nfa
);
regex!(
    CompactTaggedPrefix,
    r"(a(?:b?c?d?e?f?g?h?i?))z",
    force_backend = Nfa
);
regex!(AbsoluteErased, r"\A(?:a.|.a){4,8}b\z", force_backend = Nfa);
regex!(
    AbsoluteTagged,
    r"\A(?:(a.)|(.a)){4,8}b\z",
    force_backend = Nfa
);

struct Case {
    name: &'static str,
    pattern: &'static str,
    haystack: &'static str,
    groups: usize,
    run: fn(&str) -> usize,
}

struct GeometricCase {
    name: &'static str,
    pattern: &'static str,
    dense_unit: &'static str,
    state_bound: usize,
    expected_form: &'static str,
    run: fn(&str) -> usize,
    matching_sample: &'static str,
    captures: fn(&str) -> Option<regexity::Captures<'_>>,
}

#[unsafe(export_name = "regexity_bench_pike_measure_boundary")]
#[inline(never)]
fn pike_measure_boundary(case: &GeometricCase, haystack: &str, empty: bool) -> usize {
    if empty {
        return 0;
    }
    (case.run)(std::hint::black_box(haystack))
}

const ABSOLUTE_CASES: &[GeometricCase] = &[
    GeometricCase {
        name: "absolute-erased",
        pattern: r"\A(?:a.|.a){4,8}b\z",
        dense_unit: "a",
        state_bound: 1_024,
        expected_form: "compact-erased-generic",
        run: |s| usize::from(AbsoluteErased.is_match(s)),
        matching_sample: "aaaaaaaab",
        captures: |s| AbsoluteErased.captures(s),
    },
    GeometricCase {
        name: "absolute-tagged",
        pattern: r"\A(?:(a.)|(.a)){4,8}b\z",
        dense_unit: "a",
        state_bound: 1_024,
        expected_form: "compact-tagged-generic",
        run: |s| capture_checksum(AbsoluteTagged.captures(s)),
        matching_sample: "aaaaaaaab",
        captures: |s| AbsoluteTagged.captures(s),
    },
];

const GEOMETRIC_CASES: &[GeometricCase] = &[
    GeometricCase {
        name: "compact-prefix-erased",
        pattern: r"a(?:b?c?d?e?f?g?h?i?)z",
        dense_unit: "abcdefghi",
        state_bound: 256,
        expected_form: "compact-erased",
        run: |s| usize::from(CompactPrefix.is_match(s)),
        matching_sample: "abcdefghiz",
        captures: |s| CompactPrefix.captures(s),
    },
    GeometricCase {
        name: "compact-prefix-tagged",
        pattern: r"(a(?:b?c?d?e?f?g?h?i?))z",
        dense_unit: "abcdefghi",
        state_bound: 256,
        expected_form: "compact-tagged",
        run: |s| capture_checksum(CompactTaggedPrefix.captures(s)),
        matching_sample: "abcdefghiz",
        captures: |s| CompactTaggedPrefix.captures(s),
    },
    GeometricCase {
        name: "idle-erased",
        pattern: r"a+?b",
        dense_unit: "a",
        state_bound: 12,
        expected_form: "direct-erased",
        run: |s| usize::from(IdleErased.is_match(s)),
        matching_sample: "aaab",
        captures: |s| IdleErased.captures(s),
    },
    GeometricCase {
        name: "idle-tagged",
        pattern: r"(a+?)b",
        dense_unit: "a",
        state_bound: 12,
        expected_form: "direct-tagged",
        run: |s| capture_checksum(IdleTagged.captures(s)),
        matching_sample: "aaab",
        captures: |s| IdleTagged.captures(s),
    },
    GeometricCase {
        name: "idle-three",
        pattern: r"[a-c]+?z",
        dense_unit: "a",
        state_bound: 12,
        expected_form: "direct-erased",
        run: |s| usize::from(IdleThree.is_match(s)),
        matching_sample: "cbaz",
        captures: |s| IdleThree.captures(s),
    },
    GeometricCase {
        name: "idle-wide",
        pattern: r"[a-d]+?z",
        dense_unit: "a",
        state_bound: 12,
        expected_form: "direct-erased",
        run: |s| usize::from(IdleWide.is_match(s)),
        matching_sample: "daz",
        captures: |s| IdleWide.captures(s),
    },
    GeometricCase {
        name: "idle-unicode",
        pattern: r"\u{e9}+?z",
        dense_unit: "x",
        state_bound: 12,
        expected_form: "direct-erased",
        run: |s| usize::from(IdleUnicode.is_match(s)),
        matching_sample: "\u{e9}\u{e9}z",
        captures: |s| IdleUnicode.captures(s),
    },
    GeometricCase {
        name: "direct-erased",
        pattern: r"abZ",
        dense_unit: "ab",
        state_bound: 12,
        expected_form: "direct-erased",
        run: |s| usize::from(GeometricDirectErased.is_match(s)),
        matching_sample: "abZ",
        captures: |s| GeometricDirectErased.captures(s),
    },
    GeometricCase {
        name: "direct-tagged",
        pattern: r"(ab)Z",
        dense_unit: "ab",
        state_bound: 12,
        expected_form: "direct-tagged",
        run: |s| capture_checksum(GeometricDirectTagged.captures(s)),
        matching_sample: "abZ",
        captures: |s| GeometricDirectTagged.captures(s),
    },
    GeometricCase {
        name: "compact-erased",
        pattern: r"(?:a?b?c?d?e?f?g?h?)Z",
        dense_unit: "abcdefgh",
        state_bound: 256,
        expected_form: "compact-erased",
        run: |s| usize::from(CompactEpsilon.is_match(s)),
        matching_sample: "abcdefghZ",
        captures: |s| CompactEpsilon.captures(s),
    },
    GeometricCase {
        name: "compact-tagged",
        pattern: r"((?:a?b?c?d?e?f?g?h?))Z",
        dense_unit: "abcdefgh",
        state_bound: 256,
        expected_form: "compact-tagged",
        run: |s| capture_checksum(CompactTaggedEpsilon.captures(s)),
        matching_sample: "abcdefghZ",
        captures: |s| CompactTaggedEpsilon.captures(s),
    },
];

const CASES: &[Case] = &[
    Case {
        name: "literal-2",
        pattern: r"\Aab\z",
        haystack: "ax",
        groups: 0,
        run: |s| usize::from(Literal2.is_match(s)),
    },
    Case {
        name: "alt-2",
        pattern: r"\A(?:ab|cd)\z",
        haystack: "cx",
        groups: 0,
        run: |s| usize::from(Alt2.is_match(s)),
    },
    Case {
        name: "alt-4",
        pattern: r"\A(?:ab|cd|ef|gh)\z",
        haystack: "gx",
        groups: 0,
        run: |s| usize::from(Alt4.is_match(s)),
    },
    Case {
        name: "alt-8",
        pattern: r"\A(?:ab|cd|ef|gh|ij|kl|mn|op)\z",
        haystack: "ox",
        groups: 0,
        run: |s| usize::from(Alt8.is_match(s)),
    },
    Case {
        name: "alt-12",
        pattern: r"\A(?:ab|cd|ef|gh|ij|kl|mn|op|qr|st|uv|wx)\z",
        haystack: "wx",
        groups: 0,
        run: |s| usize::from(Alt12.is_match(s)),
    },
    Case {
        name: "tagged-literal",
        pattern: r"\A(a)b\z",
        haystack: "ab",
        groups: 1,
        run: |s| capture_checksum(TaggedLiteral.captures(s)),
    },
    Case {
        name: "tagged-alt-2",
        pattern: r"\A((?:ab|cd))\z",
        haystack: "cd",
        groups: 1,
        run: |s| capture_checksum(TaggedAlt2.captures(s)),
    },
    Case {
        name: "tagged-alt-4",
        pattern: r"\A((?:ab|cd|ef|gh))\z",
        haystack: "gh",
        groups: 1,
        run: |s| capture_checksum(TaggedAlt4.captures(s)),
    },
    Case {
        name: "tagged-alt-8",
        pattern: r"\A((?:ab|cd|ef|gh|ij|kl|mn|op))\z",
        haystack: "op",
        groups: 1,
        run: |s| capture_checksum(TaggedAlt8.captures(s)),
    },
    Case {
        name: "tagged-look",
        pattern: r"\A((?-u:\b)[a-z]+)\z",
        haystack: "abc",
        groups: 1,
        run: |s| capture_checksum(TaggedLook.captures(s)),
    },
    Case {
        name: "compact-class-sparse",
        pattern: r"(?:[acegikmoqsuwy][bdfhjlnprtvx]){2}Z",
        haystack: "zzzzzzzzzzzzzzzz",
        groups: 0,
        run: |s| usize::from(CompactClass.is_match(s)),
    },
    Case {
        name: "compact-class-dense",
        pattern: r"(?:[acegikmoqsuwy][bdfhjlnprtvx]){2}Z",
        haystack: "ababababababababY",
        groups: 0,
        run: |s| usize::from(CompactClass.is_match(s)),
    },
    Case {
        name: "compact-tagged-class-sparse",
        pattern: r"((?:[acegikmoqsuwy][bdfhjlnprtvx]){2})Z",
        haystack: "zzzzzzzzzzzzzzzz",
        groups: 1,
        run: |s| capture_checksum(CompactTaggedClass.captures(s)),
    },
    Case {
        name: "compact-tagged-class-dense",
        pattern: r"((?:[acegikmoqsuwy][bdfhjlnprtvx]){2})Z",
        haystack: "ababababababababY",
        groups: 1,
        run: |s| capture_checksum(CompactTaggedClass.captures(s)),
    },
    Case {
        name: "compact-epsilon-sparse",
        pattern: r"(?:a?b?c?d?e?f?g?h?)Z",
        haystack: "xxxxxxxxxxxxxxxx",
        groups: 0,
        run: |s| usize::from(CompactEpsilon.is_match(s)),
    },
    Case {
        name: "compact-epsilon-dense",
        pattern: r"(?:a?b?c?d?e?f?g?h?)Z",
        haystack: "abcdefghabcdefghY",
        groups: 0,
        run: |s| usize::from(CompactEpsilon.is_match(s)),
    },
    Case {
        name: "compact-tagged-epsilon-sparse",
        pattern: r"((?:a?b?c?d?e?f?g?h?))Z",
        haystack: "xxxxxxxxxxxxxxxx",
        groups: 1,
        run: |s| capture_checksum(CompactTaggedEpsilon.captures(s)),
    },
    Case {
        name: "compact-tagged-epsilon-dense",
        pattern: r"((?:a?b?c?d?e?f?g?h?))Z",
        haystack: "abcdefghabcdefghY",
        groups: 1,
        run: |s| capture_checksum(CompactTaggedEpsilon.captures(s)),
    },
    Case {
        name: "compact-assertions-sparse",
        pattern: r"(?:(?-u:\b)|a)(?:(?-u:\b)|b)(?:(?-u:\b)|c)(?:(?-u:\b)|d)Z",
        haystack: "xxxxxxxxxxxxxxxx",
        groups: 0,
        run: |s| usize::from(CompactAssertions.is_match(s)),
    },
    Case {
        name: "compact-assertions-dense",
        pattern: r"(?:(?-u:\b)|a)(?:(?-u:\b)|b)(?:(?-u:\b)|c)(?:(?-u:\b)|d)Z",
        haystack: "abcdabcdabcdabcdY",
        groups: 0,
        run: |s| usize::from(CompactAssertions.is_match(s)),
    },
    Case {
        name: "compact-tagged-assertions-sparse",
        pattern: r"((?:(?-u:\b)|a)(?:(?-u:\b)|b)(?:(?-u:\b)|c)(?:(?-u:\b)|d))Z",
        haystack: "xxxxxxxxxxxxxxxx",
        groups: 1,
        run: |s| capture_checksum(CompactTaggedAssertions.captures(s)),
    },
    Case {
        name: "compact-tagged-assertions-dense",
        pattern: r"((?:(?-u:\b)|a)(?:(?-u:\b)|b)(?:(?-u:\b)|c)(?:(?-u:\b)|d))Z",
        haystack: "abcdabcdabcdabcdY",
        groups: 1,
        run: |s| capture_checksum(CompactTaggedAssertions.captures(s)),
    },
];

fn capture_checksum(captures: Option<regexity::Captures<'_>>) -> usize {
    captures.map_or(0, |captures| {
        (0..captures.len())
            .filter_map(|group| captures.get(group))
            .map(|matched| matched.start() + matched.end() + 1)
            .sum()
    })
}

fn reference_checksum(regex: &regex::Regex, haystack: &str) -> usize {
    regex.captures(haystack).map_or(0, |captures| {
        captures
            .iter()
            .flatten()
            .map(|matched| matched.start() + matched.end() + 1)
            .sum()
    })
}

fn find_case(name: &str) -> &'static Case {
    CASES
        .iter()
        .find(|case| case.name == name)
        .unwrap_or_else(|| panic!("no CASES entry for {name}"))
}

fn find_geometric_case(name: &str) -> &'static GeometricCase {
    GEOMETRIC_CASES
        .iter()
        .chain(ABSOLUTE_CASES)
        .find(|case| case.name == name)
        .unwrap_or_else(|| panic!("no GEOMETRIC_CASES entry for {name}"))
}

fn reference(pattern: &str) -> regex::Regex {
    regex::Regex::new(pattern).expect("attribution pattern compiles in regex")
}

fn emitted_form(pattern: &str, groups: bool) -> (&'static str, usize, bool, bool) {
    let type_name = format!("Plan{}", pattern.bytes().map(usize::from).sum::<usize>());
    let (tokens, facts) = RegexBuilder::new(type_name, pattern)
        .force_backend(PlanBackend::Nfa)
        .build_reporting()
        .expect("attribution pattern compiles");
    assert_eq!(
        facts.backends.chosen,
        PlanBackend::Nfa,
        "{pattern} did not compile through the Pike backend"
    );
    let source = tokens.to_string();
    let form = if source.contains("pike_find_span_captures_static") {
        "compact-tagged"
    } else if source.contains("direct_find_span_captures") {
        "direct-tagged"
    } else if source.contains("pike_find_span_static") {
        "compact-erased"
    } else if groups {
        "compact-tagged-generic"
    } else if source.contains("pike_find_span") {
        "compact-erased-generic"
    } else {
        assert!(
            source.contains("direct Pike program has no such state"),
            "{pattern} emitted neither Pike lowering"
        );
        "direct-erased"
    };
    let start_scan = source.contains("scan_to (bytes , pos");
    let entry_scan = source.contains("let scan_from =");
    (form, source.len(), start_scan, entry_scan)
}

fn geometric_haystack(case: &GeometricCase, regime: &str, len: usize) -> String {
    assert!(len > 0);
    if regime == "unicode" {
        let mut haystack = "\u{e9}".repeat((len - 1) / 2);
        if haystack.len() < len - 1 {
            haystack.push('x');
        }
        haystack.push('Y');
        return haystack;
    }
    let mut haystack = match regime {
        "sparse" => "x".repeat(len),
        "dense" => case.dense_unit.repeat(len.div_ceil(case.dense_unit.len())),
        other => panic!("unknown geometric regime `{other}`"),
    };
    haystack.truncate(len);
    haystack.replace_range(len - 1..len, "Y");
    haystack
}

pub type NativeAction = Box<dyn Fn() -> usize>;

pub fn native_case(suite: &str, name: &str) -> (NativeAction, NativeAction, String, &'static str) {
    if suite == "pike_geometric" {
        let parts: Vec<_> = name.split('/').collect();
        let case = find_geometric_case(parts[0]);
        let text = geometric_haystack(case, parts[1], parts[2].parse().expect("native length"));
        let ours_text = text.clone();
        let reference_text = text.clone();
        let regex = reference(case.pattern);
        let ours = Box::new(move || (case.run)(std::hint::black_box(&ours_text)));
        let oracle: NativeAction = if case.expected_form.contains("tagged") {
            Box::new(move || reference_checksum(&regex, std::hint::black_box(&reference_text)))
        } else {
            Box::new(move || usize::from(regex.is_match(std::hint::black_box(&reference_text))))
        };
        return (ours, oracle, text, case.pattern);
    }
    assert_eq!(suite, "pike_attribution");
    let case = find_case(name);
    let regex = reference(case.pattern);
    let ours = Box::new(move || {
        (0..ITERATIONS)
            .map(|_| (case.run)(std::hint::black_box(case.haystack)))
            .sum()
    });
    let oracle: NativeAction = if case.groups == 0 {
        Box::new(move || {
            (0..ITERATIONS)
                .map(|_| usize::from(regex.is_match(std::hint::black_box(case.haystack))))
                .sum()
        })
    } else {
        Box::new(move || {
            (0..ITERATIONS)
                .map(|_| reference_checksum(&regex, std::hint::black_box(case.haystack)))
                .sum()
        })
    };
    (ours, oracle, case.haystack.to_owned(), case.pattern)
}

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.first().is_some_and(|arg| arg == "--profile-symbol") {
        println!("regexity_bench_pike_measure_boundary");
        return;
    }
    if args.first().is_some_and(|arg| arg == "--plans") {
        println!("name\tform\tsource_bytes\tstart_scan\tentry_scan");
        for case in CASES {
            let (form, source_bytes, start_scan, entry_scan) =
                emitted_form(case.pattern, case.groups != 0);
            println!(
                "{}\t{form}\t{source_bytes}\t{start_scan}\t{entry_scan}",
                case.name
            );
        }
        return;
    }
    if args.first().is_some_and(|arg| arg == "--geometric-plans") {
        println!("name\tform\tstate_bound\tsource_bytes\tstart_scan\tentry_scan");
        let cases = if args.get(1).is_some_and(|arg| arg == "--absolute") {
            ABSOLUTE_CASES
        } else {
            GEOMETRIC_CASES
        };
        for case in cases {
            let (form, source_bytes, start_scan, entry_scan) =
                emitted_form(case.pattern, case.expected_form.contains("tagged"));
            assert_eq!(
                form, case.expected_form,
                "{} crossed the reviewed Pike form boundary",
                case.name
            );
            println!(
                "{}\t{form}\t{}\t{source_bytes}\t{start_scan}\t{entry_scan}",
                case.name, case.state_bound
            );
        }
        return;
    }
    if args.first().is_some_and(|arg| arg == "--geometric-list") {
        let cases = if args.get(1).is_some_and(|arg| arg == "--absolute") {
            ABSOLUTE_CASES
        } else {
            GEOMETRIC_CASES
        };
        for case in cases {
            println!("{}", case.name);
        }
        return;
    }
    if args
        .first()
        .is_some_and(|arg| arg == "--geometric-match-check")
    {
        let case = find_geometric_case(&args[1]);
        let regime = &args[2];
        let len = args[3]
            .parse::<usize>()
            .expect("geometric size is an integer");
        let len = if ABSOLUTE_CASES
            .iter()
            .any(|absolute| absolute.name == case.name)
        {
            case.matching_sample.len()
        } else {
            len
        };
        let prefix = len
            .checked_sub(case.matching_sample.len())
            .expect("matching sample fits the geometric input");
        let mut haystack = match regime.as_str() {
            "sparse" => "~".repeat(prefix),
            "unicode" => {
                let mut text = "\u{e9}".repeat(prefix / 2);
                if text.len() < prefix {
                    text.push('~');
                }
                text
            }
            other => panic!("unknown matched geometric regime `{other}`"),
        };
        haystack.push_str(case.matching_sample);
        assert_eq!(haystack.len(), len);
        let regex = reference(case.pattern);
        let expected = regex
            .captures(&haystack)
            .expect("geometric matching sample matches the oracle")
            .iter()
            .map(|m| m.map(|m| (m.start(), m.end())))
            .collect::<Vec<_>>();
        let actual = (case.captures)(&haystack)
            .expect("geometric matching sample matches Regexity")
            .iter()
            .map(|m| m.map(|m| (m.start(), m.end())))
            .collect::<Vec<_>>();
        assert_eq!(actual, expected, "{} matched {regime} {len}", case.name);
        return;
    }
    if args.first().is_some_and(|arg| arg == "--geometric-check") {
        let case = find_geometric_case(&args[1]);
        let regime = &args[2];
        let len = args[3].parse().expect("geometric size is an integer");
        let haystack = geometric_haystack(case, regime, len);
        let regex = reference(case.pattern);
        assert!(
            !regex.is_match(&haystack),
            "{} {regime} {len} unexpectedly matches the oracle",
            case.name
        );
        assert_eq!(
            (case.run)(std::hint::black_box(&haystack)),
            0,
            "{} {regime} {len} unexpectedly matches Regexity",
            case.name
        );
        return;
    }
    if args.first().is_some_and(|arg| arg == "--geometric") {
        let case = find_geometric_case(&args[1]);
        let regime = &args[2];
        let len = args[3].parse().expect("geometric size is an integer");
        let haystack = geometric_haystack(case, regime, len);
        let checksum = pike_measure_boundary(
            case,
            &haystack,
            args.get(4).is_some_and(|arg| arg == "--empty"),
        );
        println!("{} {regime} {} {checksum}", case.name, haystack.len());
        return;
    }
    if args.first().is_some_and(|arg| arg == "--list") {
        for case in CASES {
            println!("{}", case.name);
        }
        return;
    }
    if args.first().is_some_and(|arg| arg == "--iterations") {
        println!("{ITERATIONS}");
        return;
    }
    if args.first().is_some_and(|arg| arg == "--check") {
        let case = find_case(&args[1]);
        let regex = reference(case.pattern);
        let expected = if case.groups == 0 {
            usize::from(regex.is_match(case.haystack))
        } else {
            reference_checksum(&regex, case.haystack)
        };
        assert_eq!(
            (case.run)(std::hint::black_box(case.haystack)),
            expected,
            "{} differs from regex",
            case.name
        );
        return;
    }

    let case = find_case(
        args.first()
            .expect("usage: pike_attribution <case> <ours|regex>"),
    );
    let engine = args
        .get(1)
        .expect("usage: pike_attribution <case> <ours|regex>");
    let regex = reference(case.pattern);
    if args.get(2).is_some_and(|arg| arg == "--empty") {
        println!("{} {}", case.haystack.len(), regex.as_str().len());
        return;
    }
    let matches: usize = match engine.as_str() {
        "ours" => (0..ITERATIONS)
            .map(|_| (case.run)(std::hint::black_box(case.haystack)))
            .sum(),
        "regex" if case.groups == 0 => (0..ITERATIONS)
            .map(|_| usize::from(regex.is_match(std::hint::black_box(case.haystack))))
            .sum(),
        "regex" => (0..ITERATIONS)
            .map(|_| reference_checksum(&regex, std::hint::black_box(case.haystack)))
            .sum(),
        other => panic!("unknown engine `{other}`"),
    };
    println!("{}\t{}\t{matches}", case.name, engine);
}

#[cfg(test)]
mod tests {
    #[test]
    fn unicode_geometric_input_preserves_requested_bytes_and_boundaries() {
        let case = super::find_geometric_case("idle-erased");
        for len in [1, 2, 3, 4, 255, 256, 257, 4_096, 4_097] {
            let haystack = super::geometric_haystack(case, "unicode", len);
            assert_eq!(haystack.len(), len);
            assert!(haystack.ends_with('Y'));
            assert!(!haystack.contains('a'));
            assert!(!haystack.contains('b'));
        }
        assert_eq!(super::geometric_haystack(case, "unicode", 4), "\u{e9}xY");
        assert_eq!(
            super::geometric_haystack(case, "unicode", 5),
            "\u{e9}\u{e9}Y"
        );
    }
}
