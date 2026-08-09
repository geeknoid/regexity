//! Follow the generated public Count binding rather than inspecting unused helpers.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::{PlanBackend, RegexBuilder, RegexOperation, dialect::Dialect};

const NOQA: &str = r"(\s*)((?:# [Nn][Oo][Qq][Aa])(?::\s?(([A-Z]+[0-9]+(?:[,\s]+)?)+))?)";

fn ident(token: &TokenTree, expected: &str) -> bool {
    matches!(token, TokenTree::Ident(name) if name == expected)
}

fn flatten(tokens: TokenStream) -> Vec<TokenTree> {
    let mut result = Vec::new();
    for token in tokens {
        if let TokenTree::Group(group) = token {
            result.extend(flatten(group.stream()));
        } else {
            result.push(token);
        }
    }
    result
}

fn functions(tokens: TokenStream, scope: &str, output: &mut BTreeMap<String, TokenStream>) {
    let tokens: Vec<_> = tokens.into_iter().collect();
    let mut index = 0;
    while index + 2 < tokens.len() {
        if ident(&tokens[index], "mod")
            && let (TokenTree::Ident(name), TokenTree::Group(body)) =
                (&tokens[index + 1], &tokens[index + 2])
            && body.delimiter() == Delimiter::Brace
        {
            functions(body.stream(), &format!("{scope}::{name}"), output);
            index += 3;
            continue;
        }
        if ident(&tokens[index], "fn")
            && let TokenTree::Ident(name) = &tokens[index + 1]
            && let Some(body) = tokens[index + 2..].iter().find_map(|token| match token {
                TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => Some(group),
                _ => None,
            })
        {
            assert!(
                output
                    .insert(format!("{scope}::{name}"), body.stream())
                    .is_none(),
                "duplicate function in one lexical scope"
            );
        }
        index += 1;
    }
}

#[expect(
    clippy::panic,
    reason = "a missing or invalid test witness must fail explicitly"
)]
fn count_binding(tokens: TokenStream) -> (String, String) {
    let tokens: Vec<_> = tokens.into_iter().collect();
    let mut bindings = Vec::new();
    for window in tokens.windows(3) {
        if ident(&window[0], "impl_regex")
            && let TokenTree::Group(arguments) = &window[2]
        {
            let arguments: Vec<_> = arguments.stream().into_iter().collect();
            let TokenTree::Ident(tag) = &arguments[1] else {
                panic!("impl_regex arm must be named")
            };
            let TokenTree::Ident(module) = &arguments[4] else {
                panic!("impl_regex module must be named")
            };
            bindings.push((tag.to_string(), format!("::{module}")));
        }
    }
    assert_eq!(bindings.len(), 1, "one top-level public matcher binding");
    bindings.pop().expect("unique public binding")
}

fn public_count(tokens: TokenStream) -> (String, String) {
    let (tag, module) = count_binding(tokens.clone());
    assert!(
        [
            "ltr_count",
            "ltr_prefilter_count",
            "ltr_memo",
            "ltr_span_memo",
            "ltr_span_operations",
            "ltr_span",
            "set",
        ]
        .contains(&tag.as_str()),
        "unrecognized public Count arm {tag}"
    );
    let mut items = BTreeMap::new();
    functions(tokens, "", &mut items);
    let entry = match tag.as_str() {
        "set" => "set",
        "ltr_span" => "run_span_from",
        _ => "count",
    };
    let root = format!("{module}::{entry}");
    assert!(items.contains_key(&root), "missing bound entry {root}");
    let mut pending = vec![root];
    let mut visited = BTreeSet::new();
    let mut reached = String::new();
    while let Some(path) = pending.pop() {
        if !visited.insert(path.clone()) {
            continue;
        }
        let body = items.get(&path).expect("resolved function");
        write!(reached, "\n{path} {{ {body} }}").expect("writing to a String cannot fail");
        let scope = path.rsplit_once("::").expect("qualified function").0;
        let flat = flatten(body.clone());
        for (index, token) in flat.iter().enumerate() {
            let TokenTree::Ident(name) = token else {
                continue;
            };
            let local = format!("{scope}::{name}");
            if items.contains_key(&local) {
                pending.push(local);
            }
            if index + 3 < flat.len()
                && matches!(&flat[index + 1], TokenTree::Punct(p) if p.as_char() == ':')
                && matches!(&flat[index + 2], TokenTree::Punct(p) if p.as_char() == ':')
                && let TokenTree::Ident(item) = &flat[index + 3]
            {
                for namespace in [format!("{scope}::{name}"), format!("::{name}")] {
                    let qualified = format!("{namespace}::{item}");
                    if items.contains_key(&qualified) {
                        pending.push(qualified);
                    }
                }
            }
        }
    }
    (tag, reached)
}

fn candidate_sets(source: &str) -> Vec<Vec<u8>> {
    fn collect(tokens: TokenStream, output: &mut Vec<Vec<u8>>) {
        let tokens: Vec<_> = tokens.into_iter().collect();
        for window in tokens.windows(2) {
            if ident(&window[0], "find_byte_set")
                && let TokenTree::Group(arguments) = &window[1]
            {
                let arguments: Vec<_> = arguments.stream().into_iter().collect();
                if arguments.len() == 6
                    && ident(&arguments[0], "bytes")
                    && ident(&arguments[2], "from")
                    && let TokenTree::Group(set) = &arguments[5]
                    && set.delimiter() == Delimiter::Bracket
                {
                    let mut bytes = Vec::new();
                    for token in set.stream() {
                        if let TokenTree::Literal(literal) = token {
                            bytes.push(
                                literal
                                    .to_string()
                                    .trim_end_matches("u8")
                                    .parse()
                                    .expect("candidate byte literal"),
                            );
                        }
                    }
                    bytes.sort_unstable();
                    output.push(bytes);
                }
            }
        }
        for token in tokens {
            if let TokenTree::Group(group) = token {
                collect(group.stream(), output);
            }
        }
    }
    let mut result = Vec::new();
    collect(
        source.parse().expect("reachable function tokens"),
        &mut result,
    );
    result
}

fn builder(pattern: &str, force: Option<PlanBackend>) -> RegexBuilder {
    let builder = RegexBuilder::new("FrozenBinding", pattern).dialect(Dialect::Rust);
    if let Some(backend) = force {
        builder.force_operation_backend(RegexOperation::Count, backend)
    } else {
        builder
    }
}

#[test]
fn natural_and_forced_noqa_bind_the_final_byte_scan_and_full_dfa_validator() {
    for force in [None, Some(PlanBackend::Dfa)] {
        let (tokens, facts) = builder(NOQA, force)
            .build_reporting()
            .expect("Noqa compiles");
        assert_eq!(facts.plans.count.backend, PlanBackend::Dfa);
        let (_, reached) = public_count(tokens);
        assert!(candidate_sets(&reached).contains(&vec![b'#']), "{reached}");
        assert!(
            reached.contains("count_f_find_end"),
            "public Count must validate the full suffix: {reached}"
        );
    }
}

#[test]
fn flattened_heldout_count_binds_multiple_first_bytes_and_trailing_validation() {
    let pattern = r"([ \t]*)([#!])([A-Z]{2})([0-9]+)(?:;[a-z]+)?";
    let (tokens, facts) = builder(pattern, Some(PlanBackend::Dfa))
        .build_reporting()
        .expect("flattened heldout compiles");
    assert_eq!(facts.plans.count.backend, PlanBackend::Dfa);
    let (_, reached) = public_count(tokens);
    assert!(
        candidate_sets(&reached).contains(&vec![b'!', b'#']),
        "{reached}"
    );
    assert!(reached.contains("count_f_find_end"), "{reached}");
}

#[test]
fn nullable_overlap_assertion_and_dotall_suffixes_do_not_get_a_hash_only_skip() {
    for pattern in [
        r"([ #]*)(#)([A-Z]{2})([0-9]+)",
        r"([ \t]*)(#?)([A-Z]?)([0-9]?)",
        r"([ \t]*)(?:)",
        r"([ \t]*)(#)([A-Z]{2})([0-9]+)\b",
        r"(?m)([ \t]*)(#)([A-Z]{2})([0-9]+)$",
        r"(?s)(.*)(#)([A-Z]{2})([0-9]+)",
    ] {
        let tokens = builder(pattern, Some(PlanBackend::Dfa))
            .build()
            .expect("decline fixture compiles");
        let (_, reached) = public_count(tokens);
        assert!(
            !candidate_sets(&reached).contains(&vec![b'#']),
            "unsound hash-only prefix omission for {pattern}: {reached}"
        );
    }
}

#[test]
fn atomic_and_right_to_left_modes_do_not_bind_a_forward_hash_only_dfa_count() {
    for rtl in [false, true] {
        let (tokens, facts) = builder(r"([ \t]*)(#)(?>[A-Z]{2})([0-9]+)", Some(PlanBackend::Dfa))
            .dialect(Dialect::DotNet)
            .right_to_left(rtl)
            .build_reporting()
            .expect("DotNet exclusion compiles");
        assert_ne!(facts.plans.count.backend, PlanBackend::Dfa, "rtl={rtl}");
        assert!(
            !tokens.to_string().contains("count_f_find_end"),
            "ineligible forced DFA must not be emitted"
        );
    }
}

#[test]
fn non_ascii_primary_and_span_count_bind_raw_byte_initializers() {
    let pattern = "(\u{e9}q|\u{f6}|q\u{e9}|\u{1f680}!)";
    for force in [None, Some(PlanBackend::Span)] {
        let tokens = builder(pattern, force)
            .bytes(true)
            .build()
            .expect("byte literals compile");
        let (_, reached) = public_count(tokens);
        assert!(reached.contains("AhoLiteralSet :: new_bytes"), "{reached}");
        for needle in [
            b"\xc3\xa9q".as_slice(),
            b"\xc3\xb6",
            b"q\xc3\xa9",
            b"\xf0\x9f\x9a\x80!",
        ] {
            let literal = proc_macro2::Literal::byte_string(needle).to_string();
            assert!(reached.contains(&literal), "missing {literal}: {reached}");
        }
        assert!(!reached.contains("LiteralSet :: new ("), "{reached}");
    }
}

#[test]
fn high_byte_escapes_bind_single_bytes_including_80_and_ff() {
    for force in [None, Some(PlanBackend::Span)] {
        let tokens = builder(r"(\x80\xff|\xff|\x80q|q\x80)", force)
            .bytes(true)
            .unicode(false)
            .build()
            .expect("raw byte pattern compiles");
        let (_, reached) = public_count(tokens);
        assert!(reached.contains("AhoLiteralSet :: new_bytes"), "{reached}");
        let literal = proc_macro2::Literal::byte_string(b"\x80\xff").to_string();
        assert!(reached.contains(&literal), "{reached}");
    }
}

#[test]
fn ascii_and_text_count_keep_the_existing_string_literal_fast_path() {
    for (pattern, bytes) in [
        (r"(ab|abc|ab|cd)", true),
        ("(\u{e9}q|\u{f6}|q\u{e9}|\u{1f680}!)", false),
    ] {
        let tokens = builder(pattern, None)
            .bytes(bytes)
            .build()
            .expect("literal pattern");
        let (_, reached) = public_count(tokens);
        assert!(!reached.contains("new_bytes"), "{reached}");
        assert!(reached.contains("LiteralSet :: new ("), "{reached}");
    }
}

#[test]
fn binding_extractor_distinguishes_memo_forwarders_from_generic_span_count() {
    for tag in ["ltr_memo", "ltr_span_memo", "ltr_span_operations"] {
        let tokens: TokenStream = format!(
            "mod bound {{ pub fn count() {{ helper(); }} fn helper() {{ raw_bytes(); }} \
             mod unused {{ pub fn count() {{ fake_scan(); }} }} }} \
             regexity::impl_regex!(@{tag} Probe, bound, str, true);"
        )
        .parse()
        .expect("synthetic generated shape");
        let (_, reached) = public_count(tokens);
        assert!(reached.contains("raw_bytes"), "{reached}");
        assert!(!reached.contains("fake_scan"), "{reached}");
    }
    let tokens: TokenStream = ("mod bound { pub fn count() { fake_scan(); } \
         pub fn run_span_from() { actual_generic_span(); } } \
         regexity::impl_regex!(@ltr_span Probe, bound, str, true);")
        .parse()
        .expect("span arm");
    let (tag, reached) = public_count(tokens);
    assert_eq!(tag, "ltr_span");
    assert!(reached.contains("actual_generic_span"), "{reached}");
    assert!(!reached.contains("fake_scan"), "{reached}");
}
