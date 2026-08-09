//! Attribute the runtime heldouts to public-bound lowerings, not unused helpers.
#![allow(
    clippy::panic,
    reason = "missing generated entries must fail these structural assertions"
)]

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{PlanBackend, RegexBuilder, RegexOperation};

fn compact(tokens: &TokenStream) -> String {
    tokens.to_string().split_whitespace().collect()
}

fn function(tokens: &TokenStream, name: &str) -> TokenStream {
    let tokens: Vec<_> = tokens.clone().into_iter().collect();
    for (index, window) in tokens.windows(2).enumerate() {
        if window[0].to_string() == "fn" && window[1].to_string() == name {
            for token in &tokens[index + 2..] {
                if let TokenTree::Group(group) = token
                    && group.delimiter() == Delimiter::Brace
                {
                    return group.stream();
                }
            }
        }
    }
    panic!("missing function {name}");
}

fn bound_onepass(tokens: &TokenStream) -> TokenStream {
    let tokens: Vec<_> = tokens.clone().into_iter().collect();
    let mut bound = None;
    for window in tokens.windows(3) {
        if window[0].to_string() == "impl_regex"
            && window[1].to_string() == "!"
            && let TokenTree::Group(arguments) = &window[2]
        {
            let args: Vec<_> = arguments.stream().into_iter().collect();
            if args.get(2).is_some_and(|name| {
                matches!(
                    name.to_string().as_str(),
                    "WholeCiPublicProof" | "NullableActualRoute"
                )
            }) {
                assert!(
                    matches!(
                        args[1].to_string().as_str(),
                        "ltr_operations" | "ltr_operations_count"
                    ),
                    "public interface must use all three OnePass operation entries"
                );
                bound = Some(args[4].to_string());
            }
        }
    }
    let bound = bound.expect("generated public impl_regex! invocation");
    for window in tokens.windows(3) {
        if window[0].to_string() == "mod"
            && window[1].to_string() == bound
            && let TokenTree::Group(group) = &window[2]
        {
            return group.stream();
        }
    }
    panic!("public operations do not bind the expected OnePass module: {bound}");
}

#[test]
fn whole_ascii_ci_33_65_68_is_the_actual_three_operation_publisher() {
    for (width, pattern) in [
        (
            33,
            r"(?i-u:(?P<outer>(abcdefghijklmnop)(abcdefghijklmnop))(?P<tail>q))",
        ),
        (
            65,
            r"(?i-u:((abcdefghijklmnop)(abcdefghijklmnop))((abcdefghijklmnop)(abcdefghijklmnop))(q))",
        ),
        (
            68,
            r"(?i-u:((abcdefghijklmnop)(abcdefghijklmnop))((abcdefghijklmnop)(abcdefghijklmnop))(qrst))",
        ),
    ] {
        let literal = format!("{}q", "abcdefghijklmnop".repeat(width / 16));
        let literal = if width == 68 {
            format!("{}qrst", "abcdefghijklmnop".repeat(4))
        } else {
            literal
        };
        assert_eq!(literal.len(), width);
        for force in [false, true] {
            let mut builder =
                RegexBuilder::new("WholeCiPublicProof", pattern).dialect(Dialect::Rust);
            if force {
                builder = builder.force_backend(PlanBackend::OnePass);
            }
            let (tokens, facts) = builder
                .build_reporting()
                .expect("whole CI fixture compiles");
            assert_eq!(facts.backends.chosen, PlanBackend::OnePass, "{pattern}");
            for operation in [
                RegexOperation::IsMatch,
                RegexOperation::Find,
                RegexOperation::Captures,
            ] {
                assert_eq!(
                    facts.operations.get(operation).backends.chosen,
                    PlanBackend::OnePass,
                    "{pattern}: {operation:?}"
                );
            }
            let module = bound_onepass(&tokens);
            let source = compact(&module);
            assert!(
                source.contains(&format!("pubconstMIN_LEN:usize={width}usize;")),
                "{pattern}: MIN_LEN must equal the full {width}-byte literal"
            );
            let candidate = compact(&function(&module, "next_candidate"));
            assert!(
                candidate.contains(&format!("CiSubstring::new(\"{literal}\")")),
                "candidate must verify the full literal: {candidate}"
            );
            assert!(candidate.contains("saturating_sub(start)<MIN_LEN"));
            let run = compact(&function(&module, "run_from"));
            assert!(run.contains("letstart=next_candidate(bytes,from)?;"));
            assert!(run.contains("letend=start+MIN_LEN;"));
            assert!(run.contains("caps["));
            assert!(!run.contains("walk("), "{run}");
            assert_eq!(
                compact(&function(&module, "run_is_match")),
                "next_candidate(bytes,from).is_some()"
            );
            for entry in ["run_find_from", "run_captures_from"] {
                assert_eq!(
                    compact(&function(&module, entry)),
                    "run_from(bytes,from)",
                    "{pattern}: {entry}"
                );
            }
        }
    }
}

#[test]
fn context_unicode_width_priority_and_repeated_captures_decline_direct_publication() {
    for (pattern, dialect) in [
        (r"(?i:(k)(s))(a)(b)(c)", Dialect::Rust),
        (r"(?i-u:(abc))\b", Dialect::Rust),
        (r"(?i-u:(abc))\z", Dialect::Rust),
        (r"(?i-u:(abc))(d?)", Dialect::Rust),
        (r"(?i-u:(abc))(d+?)", Dialect::Rust),
        (r"(?i-u:((ab)|(abc)))", Dialect::Rust),
        (r"(?i-u:(ab)){2}", Dialect::Rust),
        (r"(?i-u:((abc))()(def))", Dialect::Rust),
        (r"(?i-u:(abc))DEF", Dialect::Rust),
        (r"(?i-u:(abc))\K(d)", Dialect::Pcre),
    ] {
        let (tokens, _) = RegexBuilder::new("WholeCiDecline", pattern)
            .dialect(dialect)
            .force_backend(PlanBackend::OnePass)
            .build_reporting()
            .expect("proof decline must retain a semantic fallback");
        let source = compact(&tokens);
        assert!(
            !source.contains("letstart=next_candidate(bytes,from)?;letend=start+MIN_LEN;"),
            "unsafe direct publication: {pattern}"
        );
    }
}

#[test]
fn nullable_routes_record_actual_admission_including_advisory_declines() {
    use PlanBackend::{Nfa, OnePass, Reverse};
    for (pattern, automatic, forced_onepass) in [
        (r"(a?)*\z", Reverse, OnePass),
        (r"(a?)+\z", Reverse, OnePass),
        (r"(a?){2,}\z", Reverse, Reverse),
        (r"(a?){3,}\z", Reverse, Reverse),
        (r"(a?){2,3}\z", Reverse, Reverse),
        (r"(a?){3,4}\z", Reverse, Reverse),
        (r"(a?)*?\z", Reverse, OnePass),
        (r"(a?)+?\z", Reverse, OnePass),
        (r"(a?){2,}?\z", Reverse, Reverse),
        (r"(a?){3,}?\z", Reverse, Reverse),
        (r"((a?)*)\z", Reverse, OnePass),
        (r"((a?)+?){2,3}\z", Reverse, Reverse),
        (r"((a)|())*\z", Reverse, OnePass),
        (r"((?:a|(?m:$)))*\z", Reverse, OnePass),
        (r"((?:a|\b)){3,}\z", Nfa, Nfa),
    ] {
        for requested in [
            None,
            Some(PlanBackend::OnePass),
            Some(PlanBackend::Reverse),
            Some(PlanBackend::Nfa),
        ] {
            let mut builder =
                RegexBuilder::new("NullableActualRoute", pattern).dialect(Dialect::Rust);
            if let Some(backend) = requested {
                builder = builder.force_backend(backend);
            }
            let (tokens, facts) = builder.build_reporting().expect("nullable route compiles");
            let actual = facts.backends.chosen;
            eprintln!("{pattern}: requested={requested:?}, actual={actual:?}");
            let expected = match requested {
                None => automatic,
                Some(OnePass) => forced_onepass,
                Some(backend) => backend,
            };
            assert_eq!(
                actual, expected,
                "actual admission, including advisory declines: {pattern}/{requested:?}"
            );
            if pattern == r"(a?)*\z" {
                assert_eq!(
                    actual,
                    requested.unwrap_or(PlanBackend::Reverse),
                    "canonical blocker must genuinely exercise the requested route"
                );
                let source = compact(&tokens);
                if actual == PlanBackend::Reverse {
                    assert!(
                        source.contains("confirm::find") && source.contains("matchstate"),
                        "reverse must contain capture confirmation"
                    );
                }
                if actual == PlanBackend::OnePass {
                    let module = bound_onepass(&tokens);
                    assert!(
                        !compact(&function(&module, "run_from")).contains("letend=start+MIN_LEN;")
                    );
                }
            }
        }
    }
}
