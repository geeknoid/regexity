//! Execute actual generated pair predicates over both complete input domains.

use std::env;

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::{PlanBackend, RegexBuilder, dialect::Dialect};
use std::{fmt::Write as _, fs, process::Command};

fn emitted(pattern: &str) -> TokenStream {
    RegexBuilder::new("PairProof", pattern)
        .dialect(Dialect::Rust)
        .heuristics(false)
        .force_backend(PlanBackend::Cps)
        .build()
        .expect("pair fixture compiles")
}

fn pair_predicates(tokens: TokenStream, predicates: &mut Vec<(String, String)>) {
    let items: Vec<_> = tokens.into_iter().collect();
    for (index, item) in items.iter().enumerate() {
        if item.to_string() == "if" {
            let condition: TokenStream = items[index + 1..]
                .iter()
                .take_while(|item| {
                    !matches!(item, TokenTree::Group(body) if body.delimiter() == Delimiter::Brace)
                })
                .cloned()
                .collect();
            if condition.to_string().contains("| 0x20") {
                let argument = scalar_argument(condition.clone()).expect("scalar cast operand");
                predicates.push((argument, condition.to_string()));
            }
        }
    }
    for item in items {
        if let TokenTree::Group(group) = item {
            pair_predicates(group.stream(), predicates);
        }
    }
}

fn scalar_argument(tokens: TokenStream) -> Option<String> {
    let items: Vec<_> = tokens.into_iter().collect();
    for triple in items.windows(3) {
        if let TokenTree::Ident(argument) = &triple[0]
            && triple[1].to_string() == "as"
            && triple[2].to_string() == "u32"
        {
            return Some(argument.to_string());
        }
    }
    items.into_iter().find_map(|item| match item {
        TokenTree::Group(group) => scalar_argument(group.stream()),
        _ => None,
    })
}

#[test]
fn generated_char_and_u8_predicates_match_all_26_pairs_in_both_orders() {
    let mut source = String::new();
    let mut calls = String::new();
    for (index, (lower, reversed)) in (b'a'..=b'z')
        .flat_map(|lower| [(lower, false), (lower, true)])
        .enumerate()
    {
        let upper = lower.to_ascii_uppercase();
        let (first, second) = if reversed {
            (lower, upper)
        } else {
            (upper, lower)
        };
        let pattern = format!("([{}{}])!", char::from(first), char::from(second));
        let mut predicates = Vec::new();
        pair_predicates(emitted(&pattern), &mut predicates);
        assert!(
            !predicates.is_empty(),
            "actual generated predicate: {pattern}"
        );
        for (predicate_index, (argument, body)) in predicates.into_iter().enumerate() {
            let name = format!("pair_{index}_{predicate_index}");
            writeln!(calls, "{name}_check();").expect("harness call");
            writeln!(
                source,
                "fn {name}_char({argument}: char) -> bool {{ {body} }}\n\
                 fn {name}_byte({argument}: u8) -> bool {{ {body} }}\n\
                 fn {name}_check() {{\n\
                   for value in 0..=0x10ffff {{\n\
                     if let Some(c) = char::from_u32(value) {{\n\
                       let expected = c == {:?} || c == {:?};\n\
                       assert_eq!({name}_char(c), expected, \"char {{value:x}} pair {index}\");\n\
                     }}\n\
                   }}\n\
                   for byte in 0..=u8::MAX {{\n\
                     let expected = byte == {lower} || byte == {upper};\n\
                     assert_eq!({name}_byte(byte), expected, \"byte {{byte:x}} pair {index}\");\n\
                   }}\n\
                 }}",
                char::from(lower),
                char::from(upper),
            )
            .expect("write generated predicate harness");
        }
    }
    source.push_str("fn main() {\n");
    source.push_str(&calls);
    source.push_str("}\n");
    let directory = env::current_exe()
        .expect("test executable")
        .parent()
        .expect("deps directory")
        .join(format!("ascii-pair-phase32-{}", std::process::id()));
    fs::create_dir(&directory).expect("private predicate harness directory");
    let input = directory.join("pairs.rs");
    let binary = directory.join("pairs");
    fs::write(&input, source).expect("write actual generated Rust");
    let compiled = Command::new("rustc")
        .args(["--edition=2024", "-O"])
        .arg(&input)
        .arg("-o")
        .arg(&binary)
        .output()
        .expect("run rustc");
    assert!(
        compiled.status.success(),
        "generated char/u8 compilation: {}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let result = Command::new(&binary)
        .output()
        .expect("execute pair harness");
    assert!(
        result.status.success(),
        "generated predicate differential: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    fs::remove_dir_all(directory).expect("remove successful private harness");
}

#[test]
fn unicode_fold_orbits_and_nonpair_shapes_do_not_use_the_strict_pair_predicate() {
    for pattern in [
        r"([AB])!",
        r"([Aa0])!",
        r"([A-Za-z])!",
        r"([^Aa])!",
        r"([\x00\x20])!",
        r"([\u{100}\u{120}])!",
        r"([\u{10ffdf}\u{10ffff}])!",
        r"(?i:([k]))!",
        r"(?i:([s]))!",
    ] {
        let mut predicates = Vec::new();
        pair_predicates(emitted(pattern), &mut predicates);
        assert!(
            predicates.is_empty(),
            "nonpair must decline: {pattern}: {predicates:?}"
        );
    }
}
