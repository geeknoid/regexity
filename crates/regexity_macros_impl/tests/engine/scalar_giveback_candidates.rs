//! Attribute giveback guards to the scalar Unicode CPS loop, not a SIMD scan.

use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::{PlanBackend, RegexBuilder};

fn scalar_bodies(tokens: TokenStream) -> Vec<String> {
    let tokens: Vec<_> = tokens.into_iter().collect();
    let mut bodies = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if matches!(token, TokenTree::Ident(ident) if ident == "fn") {
            if let Some(body) = tokens[index + 2..].iter().find_map(|token| match token {
                TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => Some(
                    group
                        .stream()
                        .to_string()
                        .split_whitespace()
                        .collect::<String>(),
                ),
                _ => None,
            }) && body.contains("letmutp=end;")
                && body.contains("decode_char(bytes,end)")
                && body.contains("letmutc=count;")
            {
                bodies.push(body);
            }
        } else if let TokenTree::Group(group) = token {
            bodies.extend(scalar_bodies(group.stream()));
        }
    }
    bodies
}

fn scalar(pattern: &str) -> Vec<String> {
    let (tokens, facts) = RegexBuilder::new("ScalarGiveback", pattern)
        .dialect(Dialect::Rust)
        .force_backend(PlanBackend::Cps)
        .build_reporting()
        .expect("scalar fixture compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Cps);
    let bodies = scalar_bodies(tokens);
    assert!(
        !bodies.is_empty(),
        "missing actual scalar Unicode loop: {pattern}"
    );
    for body in &bodies {
        assert!(body.contains("prev_char_boundary(bytes,p)"), "{body}");
        assert!(body.contains("c-=1;"), "{body}");
        assert!(body.contains("ifend>=bytes.len()"), "{body}");
    }
    bodies
}

#[test]
fn required_literal_candidates_guard_only_giveback_not_the_initial_endpoint() {
    for body in scalar(r"\A([\s\S]{2,6})(?:x|yz)") {
        assert!(body.contains("p==end||bytes.get(p).is_some_and"), "{body}");
        assert!(body.contains("120u8") && body.contains("121u8"), "{body}");
        assert!(body.contains(".contains(byte)"), "{body}");
        assert!(body.contains("ifcount>=6"), "{body}");
        assert!(body.contains("ifcount<2"), "{body}");
        assert!(body.contains("ifc==2"), "{body}");
    }
}

#[test]
fn broad_ascii_suffix_uses_ranges_in_the_scalar_body() {
    // All ASCII values exceed the small exact-byte candidate representation.
    for body in scalar(r"\A([\s\S]{2,6})[\x00-\x7f]") {
        assert!(body.contains("p==end||bytes.get(p).is_some_and"), "{body}");
        assert!(body.contains("(0u8..=127u8).contains(&byte)"), "{body}");
        assert!(body.contains("false&&byte>=0x80"), "{body}");
    }
}

#[test]
fn small_ascii_class_uses_exact_candidates_in_the_scalar_body() {
    for body in scalar(r"\A([\s\S]{2,6})[a-z]") {
        assert!(body.contains("p==end||bytes.get(p).is_some_and"), "{body}");
        assert!(body.contains(".contains(byte)"), "{body}");
        for byte in b'a'..=b'z' {
            assert!(body.contains(&format!("{byte}u8")), "{body}");
        }
    }
}

#[test]
fn unicode_suffix_ranges_keep_the_conservative_high_byte_superset() {
    // Uniform membership above ASCII permits a byte-range candidate superset.
    for body in scalar(r"\A([\s\S]{2,6})[^\x00-\x60\x7b-\x7f]") {
        assert!(body.contains("p==end||bytes.get(p).is_some_and"), "{body}");
        assert!(body.contains("true&&byte>=0x80"), "{body}");
        assert!(body.contains("(97u8..=122u8).contains(&byte)"), "{body}");
    }
}

#[test]
fn nullable_and_unknown_suffixes_do_not_filter_valid_endpoints() {
    for pattern in [
        r"\A([\s\S]{2,6})(x?)",
        r"\A([\s\S]{2,6})\b",
        r"\A([\s\S]{2,6})(?:\x{e9}|x)",
        r"\A([\s\S]{2,6})[a-z\x{100}-\x{17f}]",
    ] {
        for body in scalar(pattern) {
            assert!(body.contains("p==end||true"), "{pattern}: {body}");
            assert!(
                !body.contains("bytes.get(p).is_some_and"),
                "{pattern}: {body}"
            );
        }
    }
}
