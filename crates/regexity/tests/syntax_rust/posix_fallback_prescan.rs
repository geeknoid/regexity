//! Native Rust fallback parity, including capture layout and all search operations.

use regexity::{Regex, regex};

regex!(LaterClass, r"[[:bogus]](a)[:]");
regex!(LaterLiteral, r"[[:bogus]](a):]");
regex!(NamedOptional, r"[[:bogus]](?<first>a)(b)?[:]");
regex!(TwoNamed, r"[[:bogus]](?<first>a)(?<second>b):]");
regex!(NegatedCandidate, r"[[:^bogus]](a)[:]");
regex!(EscapedCandidate, r"[[:\x62ogus]](a)[:]");
regex!(SpacedCandidate, r"(?x)[[: bogus ]](a)[:]");
regex!(UnknownTerminated, r"[[:bogus:]](a)[:]");
regex!(UnknownNegatedTerminated, r"[[:^bogus:]](a)[:]");
regex!(NearBuiltin, r"[[:digitx:]](a)[:]");
regex!(UppercaseBuiltin, r"[[:DIGIT:]](a)[:]");
regex!(EmptyCandidate, r"[[:]](a)[:]");
regex!(KnownBuiltin, r"[[:digit:]](?<first>a)[:]");
regex!(KnownNegatedBuiltin, r"[[:^digit:]](?<first>a)[:]");
regex!(PcreBuiltin, r"[[:digit:]](?<first>a)[:]", dialect = Pcre);
regex!(GoBuiltin, r"[[:digit:]](?<first>a)[:]", dialect = Go);

type Span = Option<(usize, usize)>;
type Groups = Vec<Span>;

fn native_groups(c: &regexity::Captures<'_>) -> Groups {
    (0..c.len())
        .map(|i| c.get(i).map(|m| (m.start(), m.end())))
        .collect()
}

fn reference_groups(c: &regex::Captures<'_>) -> Groups {
    (0..c.len())
        .map(|i| c.get(i).map(|m| (m.start(), m.end())))
        .collect()
}

#[expect(
    clippy::too_many_lines,
    reason = "compare all seventeen operations together"
)]
fn parity(native: &impl Regex) {
    let reference = regex::Regex::new(native.as_str()).expect("reference admits fixture");
    assert_eq!(native.captures_len(), reference.captures_len());
    assert_eq!(
        native.static_captures_len(),
        reference.static_captures_len()
    );
    let names: Vec<_> = reference.capture_names().collect();
    assert_eq!(native.capture_names().collect::<Vec<_>>(), names);
    let mut native_locs = native.capture_locations();
    let mut reference_locs = reference.capture_locations();
    let inputs: [&str; 20] = [
        "",
        "a",
        ":",
        "]",
        "ba:",
        "ba:]",
        "bab:",
        "bab:]",
        "1a:",
        "^a:",
        " ba: ba: ba: ",
        " ba:] ba:] ba:] ",
        "bab: ba: bab: ba:",
        "\u{e9}ba:",
        "ba:\u{e9}ba:",
        "\nxxba:\n",
        "no match",
        "0a: 9a: ba:",
        "[ba:]",
        ":a:",
    ];
    for input in inputs {
        let context = (native.as_str(), input);
        assert_eq!(
            native.is_match(input),
            reference.is_match(input),
            "{context:?}"
        );
        assert_eq!(
            native.find(input).map(|m| (m.start(), m.end())),
            reference.find(input).map(|m| (m.start(), m.end())),
            "{context:?}"
        );
        let expected_spans: Vec<_> = reference
            .find_iter(input)
            .map(|m| (m.start(), m.end()))
            .collect();
        assert_eq!(
            native
                .find_iter(input)
                .map(|m| (m.start(), m.end()))
                .collect::<Vec<_>>(),
            expected_spans,
            "{context:?}"
        );
        assert_eq!(
            native.captures(input).as_ref().map(native_groups),
            reference.captures(input).as_ref().map(reference_groups),
            "{context:?}"
        );
        assert_eq!(
            native
                .captures_iter(input)
                .map(|c| Some(native_groups(&c)))
                .collect::<Vec<_>>(),
            reference
                .captures_iter(input)
                .map(|c| Some(reference_groups(&c)))
                .collect::<Vec<_>>(),
            "{context:?}"
        );
        if let (Some(actual), Some(expected)) = (native.captures(input), reference.captures(input))
        {
            for name in names.iter().flatten() {
                assert_eq!(
                    actual.name(name).map(|m| (m.start(), m.end(), m.as_str())),
                    expected
                        .name(name)
                        .map(|m| (m.start(), m.end(), m.as_str())),
                    "{context:?}: {name}"
                );
            }
        }
        let actual = native.captures_read(&mut native_locs, input);
        let expected = reference.captures_read(&mut reference_locs, input);
        assert_eq!(
            actual.map(|m| (m.start(), m.end())),
            expected.map(|m| (m.start(), m.end())),
            "{context:?}"
        );
        if actual.is_some() {
            assert_eq!(
                (0..native_locs.len())
                    .map(|i| native_locs.get(i))
                    .collect::<Groups>(),
                (0..reference_locs.len())
                    .map(|i| reference_locs.get(i))
                    .collect::<Groups>(),
                "{context:?}"
            );
        }
        for offset in
            (0..=input.len() + 1).filter(|&i| i > input.len() || input.is_char_boundary(i))
        {
            assert_eq!(
                native.is_match_at(input, offset),
                reference.is_match_at(input, offset),
                "{context:?}: offset {offset}"
            );
            assert_eq!(
                native.find_at(input, offset).map(|m| (m.start(), m.end())),
                reference
                    .find_at(input, offset)
                    .map(|m| (m.start(), m.end())),
                "{context:?}: offset {offset}"
            );
            assert_eq!(
                native
                    .captures_at(input, offset)
                    .as_ref()
                    .map(native_groups),
                reference
                    .captures_at(input, offset)
                    .as_ref()
                    .map(reference_groups),
                "{context:?}: offset {offset}"
            );
            let actual = native.captures_read_at(&mut native_locs, input, offset);
            let expected = reference.captures_read_at(&mut reference_locs, input, offset);
            assert_eq!(
                actual.map(|m| (m.start(), m.end())),
                expected.map(|m| (m.start(), m.end())),
                "{context:?}: offset {offset}"
            );
            if actual.is_some() {
                assert_eq!(
                    (0..native_locs.len())
                        .map(|i| native_locs.get(i))
                        .collect::<Groups>(),
                    (0..reference_locs.len())
                        .map(|i| reference_locs.get(i))
                        .collect::<Groups>(),
                    "{context:?}: offset {offset}"
                );
            }
        }
        assert_eq!(native.count(input), expected_spans.len(), "{context:?}");
        assert_eq!(
            native.count_span_bytes(input),
            expected_spans
                .iter()
                .map(|&(start, end)| end - start)
                .sum::<usize>(),
            "{context:?}"
        );
        let replacement = "<${0}|${1}|${first}|${second}>";
        assert_eq!(
            native.replace(input, replacement),
            reference.replace(input, replacement),
            "{context:?}"
        );
        assert_eq!(
            native.replace_all(input, replacement),
            reference.replace_all(input, replacement),
            "{context:?}"
        );
        assert_eq!(
            native.replacen(input, 2, replacement),
            reference.replacen(input, 2, replacement),
            "{context:?}"
        );
        assert_eq!(
            native.split(input).collect::<Vec<_>>(),
            reference.split(input).collect::<Vec<_>>(),
            "{context:?}"
        );
        assert_eq!(
            native.splitn(input, 3).collect::<Vec<_>>(),
            reference.splitn(input, 3).collect::<Vec<_>>(),
            "{context:?}"
        );
    }
}

#[test]
fn later_class_capture_has_the_reference_span() {
    let captures = LaterClass.captures("ba:").expect("regression must match");
    assert_eq!(
        Some(native_groups(&captures)),
        Some(vec![Some((0, 3)), Some((1, 2))])
    );
    parity(&LaterClass);
}

#[test]
fn later_literal_capture_has_the_reference_span() {
    let captures = LaterLiteral
        .captures("ba:]")
        .expect("regression must match");
    assert_eq!(
        Some(native_groups(&captures)),
        Some(vec![Some((0, 4)), Some((1, 2))])
    );
    parity(&LaterLiteral);
}

#[test]
fn optional_named_capture_layout_and_reused_locations() {
    parity(&NamedOptional);
}

#[test]
fn multiple_named_captures_before_later_terminator() {
    parity(&TwoNamed);
}

#[test]
fn negated_tentative_name_falls_back() {
    parity(&NegatedCandidate);
}

#[test]
fn escaped_tentative_name_falls_back() {
    parity(&EscapedCandidate);
}

#[test]
fn extended_mode_tentative_name_falls_back() {
    parity(&SpacedCandidate);
}

#[test]
fn reference_admitted_unknown_terminated_names_fall_back() {
    parity(&UnknownTerminated);
    parity(&UnknownNegatedTerminated);
    parity(&NearBuiltin);
    parity(&UppercaseBuiltin);
}

#[test]
fn empty_tentative_name_falls_back() {
    parity(&EmptyCandidate);
}

#[test]
fn known_builtin_and_non_rust_controls() {
    parity(&KnownBuiltin);
    parity(&KnownNegatedBuiltin);
    parity(&PcreBuiltin);
    parity(&GoBuiltin);
}
