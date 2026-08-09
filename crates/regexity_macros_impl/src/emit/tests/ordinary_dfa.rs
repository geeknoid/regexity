//! The emitted table encoding, checked against the compiler's plain tables.

use proc_macro2::{Delimiter, TokenStream, TokenTree};

use crate::builder::regex_options::RegexOptions;
use crate::dialect::Dialect;
use crate::emit::count::acceleration::CountAcceleration;
use crate::emit::dfa::{TableEncoding, WalkAcceleration, select_acceleration};

#[test]
fn encoded_tables_walk_like_the_compiled_tables() {
    use crate::dfa_search::{
        DfaTables, find_any_end, find_any_start, find_end, find_end_accelerated, find_start,
    };
    use regexity_core::dfa::DFA_SPECIAL_FLAG;

    let mut accelerated_tables = 0;
    let mut numbered_last = 0;
    let mut shifted_tables = 0;
    for pattern in [
        r"\A[a-z]{2,3}[0-9]",
        r"[a-z]*",
        r"[a-z]+?",
        r"[a-z]+ing",
        r"(?m:^[a-z]{1,2}$)",
        r"\b[a-z]{1,2}\b",
        r"\b\w+\b",
        r#""(.*?)""#,
        r"(?:ab|a|[a-z]{2})",
        r"(?s:.){1,2}\z",
        r"[0-9]+\.[0-9]+",
        // Unicode digits make a table too large for unshifted row offsets.
        r"\A(?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\.(?:0|[1-9]\d*|\d*[a-z-][0-9a-z-]*))*\z",
    ] {
        let parsed =
            crate::parser::parse_with(pattern, RegexOptions::NONE, b'\n', Dialect::Rust.profile())
                .expect("Rust fixture parses");
        let compiled = crate::dfa::compile(&parsed.root, b'\n', false).expect("regular DFA");
        for dfa in [&compiled.forward, &compiled.reverse] {
            let plain = DfaTables {
                byte_classes: &dfa.byte_classes,
                class_count: dfa.class_count,
                trans: &dfa.trans,
                eoi_match: &dfa.eoi_match,
                starts: &dfa.starts,
                quit_non_ascii: compiled.quit_non_ascii,
                premultiplied: false,
                row_shift: 0,
                ordinary_limit: 0,
            };
            let acceleration = select_acceleration(dfa, &[]);
            let accelerated: Vec<u16> = acceleration
                .iter()
                .map(|&(state, _, _)| state)
                .chain(CountAcceleration::analyze(dfa).map(|plan| plan.state()))
                .chain(WalkAcceleration::select(dfa).states())
                .collect();
            let encoding = TableEncoding::of(dfa);
            let trans = encoding.transitions(dfa, &accelerated);
            let starts = dfa.starts.map(|state| encoding.id(state));
            shifted_tables += usize::from(encoding.row_shift() > 0);
            let fast = DfaTables {
                trans: &trans,
                starts: &starts,
                class_count: encoding.stride(),
                premultiplied: encoding.premultiplied(),
                row_shift: encoding.row_shift(),
                ordinary_limit: encoding.limit(),
                ..plain
            };
            accelerated_tables += usize::from(acceleration.is_some());
            numbered_last += usize::from(acceleration.as_ref().is_some_and(|(state, _, _)| {
                encoding.accelerated_from(dfa, &accelerated, &[*state]) != DFA_SPECIAL_FLAG
            }));
            for input in [
                b"".as_slice(),
                b"a",
                b"ab",
                b"aba0",
                b" aa\nab\n",
                b"singing and ringing",
                b"say \"hi\" and \"bye\"",
                b"3.14 and 2.71828 ",
                b"\0a\xff",
                b"\xc3\xa9a",
                b"a\xf0\x9f\xa6\x80",
                b"ab\xff",
                b"\r\nab\r\n",
                b"00.1a-2.0",
                b"12.\xd9\xa3x.7",
            ] {
                for at in (0..=input.len()).chain([input.len() + 1]) {
                    let expected = find_end(&plain, input, at, b'\n');
                    assert_eq!(
                        find_end(&fast, input, at, b'\n'),
                        expected,
                        "{pattern}, {input:?}, from={at}"
                    );
                    assert_eq!(
                        find_any_end(&fast, input, at, b'\n'),
                        find_any_end(&plain, input, at, b'\n'),
                        "early {pattern}, {input:?}, from={at}"
                    );
                    if let Some((state, exits, high)) = &acceleration {
                        let scan = |bytes: &[u8], from: usize| {
                            (from..bytes.len()).find(|&at| {
                                (*high && bytes[at] >= 128) || exits.contains(&bytes[at])
                            })
                        };
                        assert_eq!(
                            find_end_accelerated::<false, false, 0>(
                                &fast,
                                input,
                                at,
                                b'\n',
                                usize::MAX,
                                encoding.accelerated_from(dfa, &accelerated, &[*state]),
                                encoding.id(*state),
                                scan,
                                None,
                            ),
                            expected,
                            "accelerated {pattern}, {input:?}, from={at}"
                        );
                    }
                    if at <= input.len() {
                        for floor in 0..=at {
                            assert_eq!(
                                find_start(&fast, input, at, floor, b'\n'),
                                find_start(&plain, input, at, floor, b'\n'),
                            );
                            assert_eq!(
                                find_any_start(&fast, input, at, floor, b'\n'),
                                find_any_start(&plain, input, at, floor, b'\n'),
                            );
                        }
                    }
                }
            }
        }
    }
    assert!(
        accelerated_tables >= 3,
        "only {accelerated_tables} accelerated tables"
    );
    // Compilation numbers the accelerated states last, which is what lets the
    // walk find their entries without marks.
    assert_eq!(numbered_last, accelerated_tables);
    assert!(
        shifted_tables > 0,
        "no table names its states by shifted offsets"
    );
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
        assert!(
            module
                .to_string()
                .contains("pub use run_find_from as run_captures_from"),
            "{module}"
        );
        assert!(
            body("count").contains("f_is_match"),
            "{pattern}: {}",
            body("count")
        );
        assert!(body("f_is_match").contains("f_find_any_end"));
        assert!(body("f_find_any_end").contains("f_walk"));
        assert!(body("run_from").contains("f_find_end"));
        assert!(body("f_find_end").contains("f_walk"));
        let walk = body("f_walk");
        assert!(
            ["walk_end", "find_end_accelerated"]
                .iter()
                .any(|helper| walk.contains(&format!("helpers :: {helper} ::"))),
            "{pattern}: {walk}"
        );
        assert!(
            walk.contains("let mut walk_tables = f_tables () ;")
                && walk.contains("(& walk_tables , bytes , from"),
            "{pattern}: {walk}"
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
    }
}

#[test]
fn start_literals_cover_every_match_the_idle_start_state_can_begin() {
    let start_literals = |pattern: &str, bytes: bool| {
        let parsed =
            crate::parser::parse_with(pattern, RegexOptions::NONE, b'\n', Dialect::Rust.profile())
                .expect("Rust fixture parses");
        crate::dfa::compile(&parsed.root, b'\n', bytes)
            .expect("regular DFA")
            .start_literals
    };
    let owned = |literals: &[&str]| {
        Some(crate::emit::StartLiterals {
            literals: literals.iter().map(|&s| s.to_owned()).collect(),
            ci: false,
            group: false,
            delayed: false,
            stops: Vec::new(),
            back: 0,
        })
    };
    // A branch anchored to the start cannot begin a match the idle state finds.
    assert_eq!(
        start_literals(r"^(season (\d+))|(specials)", false),
        owned(&["specials"])
    );
    assert_eq!(
        start_literals(r"(?:foo|barn)\d+", false),
        owned(&["foo", "barn"])
    );
    for declined in [
        // Every match is anchored, so no state idles after the first byte.
        r"^foo",
        // A one-byte literal finds nothing the exit scanner does not.
        r"a|foo",
        // Case-insensitive literals too short for a ci-Teddy fingerprint
        // must have few spellings, none of them above ASCII.
        r"(?i)fooo|ba",
        r"(?i)ok|ba",
        // A match may begin with something other than a literal.
        r"foo|\d+",
        r"(?:foo)?bar",
        // A scan for rare exits skips as far as a literal search.
        r"\bfoo",
        r"(?i)\bfoo",
    ] {
        assert_eq!(start_literals(declined, false), None, "{declined}");
    }
    // A literal above ASCII is searched for as its UTF-8 bytes, which spell it
    // only in a `str` haystack, where each occurrence starts a character.
    assert_eq!(
        start_literals(r"caf\x{e9}|tea", false),
        owned(&["caf\u{e9}", "tea"])
    );
    assert_eq!(start_literals(r"caf\x{e9}|tea", true), None);
    assert_eq!(start_literals(r"foo|bar", true), owned(&["foo", "bar"]));
    assert_eq!(
        start_literals(r"0[xX][\da-f]+|0[bB][01]+", false),
        owned(&["0x", "0X", "0b", "0B"])
    );
    // Starts that differ by word context form an idle group the literals scan.
    let boundary = start_literals(r"\b(?:then|also|into)", false).expect("group literals");
    assert_eq!((boundary.literals.len(), boundary.group), (3, true));
    // A table that quits on any byte above `0x7f` needs no stops.
    let quitting = start_literals(r"(?i)\b(?:then|also|into)", false).expect("folded literals");
    assert!(quitting.ci && quitting.stops.is_empty());
    // `ſ` folds to `s` and the Kelvin sign to `k`, which an ASCII-folding
    // search cannot see, so it stops at each of them, the `k` two bytes in.
    let folded = start_literals(r"(?i)secret|token", false).expect("folded literals");
    assert_eq!(
        (folded.ci, folded.group, folded.stops, folded.back),
        (true, false, vec!['\u{17f}', '\u{212a}'], 2)
    );
    let unfolded = start_literals(r"(?i)then|into|area", false).expect("folded literals");
    assert!(unfolded.stops.is_empty());
}
