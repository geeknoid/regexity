//! Independent interpretation of the emitted byte predicates, not their builder.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use quote::quote;

use crate::dfa::Dfa;
use crate::dialect::Dialect;
use crate::emit::dfa::emit_table;
use crate::regex_options::RegexOptions;

fn emitted(table: &Dfa) -> TokenStream {
    emit_table(table, "F", false, &quote!(::regexity), &quote!(pub))
}

fn state_match(tokens: TokenStream) -> Option<TokenStream> {
    let tokens: Vec<_> = tokens.into_iter().collect();
    for window in tokens.windows(3) {
        if window[0].to_string() == "match"
            && window[1].to_string() == "state"
            && let TokenTree::Group(group) = &window[2]
        {
            assert_eq!(group.delimiter(), Delimiter::Brace);
            return Some(group.stream());
        }
    }
    tokens.into_iter().find_map(|token| match token {
        TokenTree::Group(group) => state_match(group.stream()),
        _ => None,
    })
}

fn number(token: &TokenTree) -> u16 {
    let text = token.to_string();
    text.chars()
        .take_while(char::is_ascii_digit)
        .collect::<String>()
        .parse()
        .expect("emitted decimal literal")
}

fn arms(tokens: TokenStream) -> Vec<Vec<TokenTree>> {
    let mut result = vec![Vec::new()];
    for token in tokens {
        if token.to_string() == "," {
            result.push(Vec::new());
        } else {
            result.last_mut().expect("initial arm").push(token);
        }
    }
    result.retain(|arm| !arm.is_empty());
    result
}

fn evaluate(dispatch: &TokenStream, state: usize, byte: u8) -> u16 {
    for arm in arms(dispatch.clone()) {
        if arm[0].to_string() == "_" {
            return number(arm.last().expect("default value"));
        }
        if usize::from(number(&arm[0])) != state {
            continue;
        }
        let TokenTree::Group(body) = arm.last().expect("byte match body") else {
            panic!("expected nested byte match");
        };
        for case in arms(body.stream()) {
            let arrow = case
                .windows(2)
                .position(|pair| pair[0].to_string() == "=" && pair[1].to_string() == ">")
                .expect("match arm arrow");
            let matches = case[0].to_string() == "_"
                || case[..arrow]
                    .split(|token| token.to_string() == "|")
                    .any(|range| {
                        assert_eq!(range.len(), 5, "inclusive range syntax");
                        assert_eq!(
                            range[1..4]
                                .iter()
                                .map(ToString::to_string)
                                .collect::<String>(),
                            "..="
                        );
                        (number(&range[0])..=number(&range[4])).contains(&u16::from(byte))
                    });
            if matches {
                return number(&case[arrow + 2]);
            }
        }
        panic!("byte match must be exhaustive");
    }
    panic!("state match must be exhaustive");
}

fn table(states: usize, entry: impl Fn(usize, u8) -> u16) -> Dfa {
    Dfa {
        byte_classes: core::array::from_fn(|index| u8::try_from(index).expect("byte index")),
        class_count: 256,
        trans: (0..states)
            .flat_map(|state| {
                let entry = &entry;
                (u8::MIN..=u8::MAX).map(move |byte| entry(state, byte))
            })
            .collect(),
        eoi_match: (0..states).map(|state| state % 2 == 1).collect(),
        starts: [1; 4],
    }
}

fn exact(table: &Dfa) {
    let output = emitted(table);
    assert!(output.to_string().contains("find_end_dispatched"));
    let dispatch = state_match(output).expect("actual emitted dispatch closure");
    for state in 0..table.eoi_match.len() {
        for byte in u8::MIN..=u8::MAX {
            let expected = table.trans
                [state * table.class_count + usize::from(table.byte_classes[usize::from(byte)])];
            assert_eq!(
                evaluate(&dispatch, state, byte),
                expected,
                "state={state}, byte={byte}"
            );
        }
    }
}

#[test]
fn exact_entries_preserve_flags_for_identical_destinations() {
    exact(&table(4, |state, byte| {
        if state == 0 {
            0
        } else {
            match byte {
                0 | 255 => 0x8000,
                1..=63 | 128..=191 => 0,
                64..=127 => 0x8002,
                _ => 0x8003,
            }
        }
    }));
}

#[test]
fn adjacent_classes_merge_without_filling_disjoint_holes() {
    let dfa = table(2, |state, byte| {
        if state == 0 {
            0
        } else if matches!(byte, 0..=2 | 4..=6 | 254..=255) {
            0x8001
        } else {
            0
        }
    });
    exact(&dfa);
    let dispatch = state_match(emitted(&dfa)).expect("dispatch");
    assert_eq!(dispatch.to_string().matches("..=").count(), 3);
}

#[test]
fn full_alphabet_and_dead_only_rows_need_no_explicit_ranges() {
    let dfa = table(3, |state, _| if state == 1 { 0x8002 } else { 0 });
    exact(&dfa);
    assert!(
        !state_match(emitted(&dfa))
            .expect("dispatch")
            .to_string()
            .contains("..=")
    );
}

#[test]
fn exactly_sixteen_states_admit_but_seventeen_decline() {
    let make = |states| table(states, |state, _| if state == 0 { 0 } else { 0x8001 });
    exact(&make(16));
    let declined = emitted(&make(17)).to_string();
    assert!(!declined.contains("find_end_dispatched"));
    assert!(declined.contains("find_any_end"));
}

#[test]
fn exactly_sixty_four_nondefault_ranges_admit_but_sixty_five_decline() {
    let make = |ranges: u8| {
        table(2, |state, byte| {
            if state != 0 && byte % 2 == 0 && byte / 2 < ranges {
                0x8001
            } else {
                0
            }
        })
    };
    exact(&make(64));
    let declined = emitted(&make(65)).to_string();
    assert!(!declined.contains("find_end_dispatched"));
    assert!(declined.contains("find_any_end"));
}

#[test]
fn range_budget_is_global_across_states() {
    let make = |last: u8| {
        table(3, |state, byte| {
            let ranges = if state == 1 { 32 } else { last };
            if state != 0 && byte % 2 == 0 && byte / 2 < ranges {
                0x8001
            } else {
                0
            }
        })
    };
    exact(&make(32));
    assert!(
        !emitted(&make(33))
            .to_string()
            .contains("find_end_dispatched")
    );
}

#[test]
fn scanner_eligible_table_retains_accelerated_walk() {
    let dfa = table(
        2,
        |state, byte| {
            if state == 0 || byte == b'!' { 0 } else { 1 }
        },
    );
    let output = emitted(&dfa).to_string();
    assert!(output.contains("find_end_accelerated"));
    assert!(!output.contains("find_end_dispatched"));
}

#[test]
fn actual_compiler_tables_preserve_every_byte_entry() {
    let mut admitted = 0;
    for pattern in [
        r"\A[a-z]{2,3}[0-9]",
        r"\A(?:[a-f][0-9]|[d-z][0-7])",
        r"[a-z]+?",
        r"[a-z]*",
        r"(?m:^[a-z]{1,2}$)",
        r"(?-u:\b)[a-z]{1,2}(?-u:\b)",
        r"\b[a-z]{1,2}\b",
        r"\A\b[a-z]{1,2}\b",
        r"(?:ab|a|[a-z]{2})",
        r"(?s:.){1,2}\z",
    ] {
        let parsed =
            crate::parser::parse_with(pattern, RegexOptions::NONE, b'\n', Dialect::Rust.profile())
                .expect("Rust fixture parses");
        let compiled = crate::dfa::compile(&parsed.root, b'\n', false).expect("regular DFA");
        for dfa in [&compiled.forward, &compiled.reverse] {
            if state_match(emitted(dfa)).is_some() {
                exact(dfa);
                admitted += 1;
            }
        }
    }
    assert!(
        admitted >= 6,
        "only {admitted} actual tables reached predicate dispatch"
    );
}

#[test]
fn emitted_predicates_preserve_shared_walk_context_eoi_and_quit() {
    use crate::dfa_search::{DfaTables, find_any_end, find_end, find_end_dispatched};

    let mut admitted = 0;
    for pattern in [
        r"\A[a-z]{2,3}[0-9]",
        r"[a-z]*",
        r"[a-z]+?",
        r"(?m:^[a-z]{1,2}$)",
        r"(?-u:\b)[a-z]{1,2}(?-u:\b)",
        r"\b[a-z]{1,2}\b",
        r"\A\b[a-z]{1,2}\b",
        r"(?:ab|a|[a-z]{2})",
        r"(?s:.){1,2}\z",
    ] {
        let parsed =
            crate::parser::parse_with(pattern, RegexOptions::NONE, b'\n', Dialect::Rust.profile())
                .expect("Rust fixture parses");
        let compiled = crate::dfa::compile(&parsed.root, b'\n', false).expect("regular DFA");
        let dfa = &compiled.forward;
        let Some(dispatch) = state_match(emitted(dfa)) else {
            continue;
        };
        admitted += 1;
        let tables = DfaTables {
            byte_classes: &dfa.byte_classes,
            class_count: dfa.class_count,
            trans: &dfa.trans,
            eoi_match: &dfa.eoi_match,
            starts: &dfa.starts,
            quit_non_ascii: compiled.quit_non_ascii,
        };
        for input in [
            b"".as_slice(),
            b"a",
            b"ab",
            b"aba0",
            b" aa\nab\n",
            b"\0a\xff",
            b"\xc3\xa9a",
            b"a\xf0\x9f\xa6\x80",
            b"\x80ab",
            b"ab\xff",
            b"\r\nab\r\n",
        ] {
            for at in (0..=input.len()).chain([input.len() + 1, usize::MAX]) {
                let transition = |state, byte| evaluate(&dispatch, usize::from(state), byte);
                assert_eq!(
                    find_end_dispatched::<false>(&tables, input, at, b'\n', transition),
                    find_end(&tables, input, at, b'\n'),
                    "{pattern}, {input:?}, from={at}"
                );
                assert_eq!(
                    find_end_dispatched::<true>(&tables, input, at, b'\n', transition),
                    find_any_end(&tables, input, at, b'\n'),
                    "early {pattern}, {input:?}, from={at}"
                );
            }
        }
    }
    assert!(admitted >= 3, "only {admitted} forward tables admitted");
}

fn named_body(tokens: TokenStream, kind: &str, name: &str) -> Option<TokenStream> {
    let tokens: Vec<_> = tokens.into_iter().collect();
    let start = tokens
        .windows(2)
        .position(|pair| pair[0].to_string() == kind && pair[1].to_string() == name)?;
    tokens[start + 2..].iter().find_map(|token| match token {
        TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => Some(group.stream()),
        _ => None,
    })
}

#[test]
fn forced_public_group_zero_operations_bind_the_actual_forward_predicate_walk() {
    use crate::{PlanBackend, RegexBuilder};

    for pattern in [r"\A[a-z]{2,3}[0-9]", r"\A(?:[a-f][0-9]|[d-z][0-7])"] {
        let (output, facts) = RegexBuilder::new("Heldout", pattern)
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::Dfa)
            .build_reporting()
            .expect("public builder");
        assert_eq!(facts.backends.chosen, PlanBackend::Dfa);
        let top: Vec<_> = output.clone().into_iter().collect();
        let binding = top
            .windows(3)
            .find_map(|tokens| {
                if tokens[0].to_string() != "impl_regex" || tokens[1].to_string() != "!" {
                    return None;
                }
                match &tokens[2] {
                    TokenTree::Group(group) => Some(group.stream().to_string()),
                    _ => None,
                }
            })
            .expect("actual public trait binding");
        assert!(
            binding.contains("ltr_operations_count Heldout , __regexity_heldout"),
            "{binding}"
        );
        let module = named_body(output, "mod", "__regexity_heldout").expect("bound module");
        let body = |name| {
            named_body(module.clone(), "fn", name)
                .expect("bound operation")
                .to_string()
        };
        assert!(body("run_find_from").contains("run_from"));
        assert!(body("run_captures_from").contains("run_from"));
        assert!(
            body("count").contains("run_from"),
            "{pattern}: {}",
            body("count")
        );
        assert!(body("run_from").contains("f_find_end"));
        assert!(body("f_find_end").contains("f_walk"));
        assert!(
            body("f_walk").contains("find_end_dispatched"),
            "{pattern}: {}",
            body("f_walk")
        );
    }
}

#[test]
fn native_capture_recipes_do_not_misattribute_accelerated_walks() {
    use crate::{PlanBackend, RegexBuilder};

    for pattern in [
        r#""(.*?)""#,
        r"#([\da-zA-Z]{2})+",
        r"%([0-9A-F]{2})",
        r"[-_]([a-z])",
    ] {
        let (output, facts) = RegexBuilder::new("NativeHeldout", pattern)
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::Dfa)
            .build_reporting()
            .expect("native recipe builds");
        let module = named_body(output, "mod", "__regexity_nativeheldout").expect("public module");
        let Some(walk) = named_body(module.clone(), "fn", "f_walk") else {
            assert_eq!(facts.backends.chosen, PlanBackend::OnePass, "{pattern}");
            assert_eq!(
                facts.plans.captures.backend,
                PlanBackend::OnePass,
                "{pattern}"
            );
            continue;
        };
        assert_eq!(facts.backends.chosen, PlanBackend::Dfa, "{pattern}");
        let walk = walk.to_string();
        assert!(walk.contains("find_end_accelerated"), "{pattern}: {walk}");
        assert!(!walk.contains("find_end_dispatched"), "{pattern}");
        let captures = named_body(module, "fn", "run_captures_from")
            .expect("actual capture operation")
            .to_string();
        assert!(
            !captures.contains("find_end_dispatched"),
            "captures require tagged recovery"
        );
    }
}
