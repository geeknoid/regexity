//! Source-bound contracts retaining marker-window holdouts for the stronger CPS guard.

use std::path::Path;
use std::process;

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::{PlanBackend, RegexBuilder, dialect::Dialect};
use std::{fmt::Write as _, fs, process::Command};

fn emitted(min: usize, max: usize) -> TokenStream {
    let pattern =
        format!("[0-9]{{{min},{max}}}-hs33|[0-9]{{{min},{max}}}-ir34|[0-9]{{{min},{max}}}-jq35");
    let (tokens, facts) = RegexBuilder::new("MarkerProof", &pattern)
        .dialect(Dialect::Rust)
        .heuristics(false)
        .force_backend(PlanBackend::Cps)
        .build_reporting()
        .expect("forced CPS marker fixture");
    assert_eq!(facts.operations.find().backends.chosen, PlanBackend::Cps);
    tokens
}

fn guarded_groups(tokens: TokenStream, found: &mut Vec<Vec<TokenTree>>) {
    for token in tokens {
        if let TokenTree::Group(group) = token {
            let items: Vec<_> = group.stream().into_iter().collect();
            if items
                .windows(2)
                .any(|pair| pair[0].to_string() == "let" && pair[1].to_string() == "prefix_limit")
            {
                found.push(items);
            } else {
                guarded_groups(group.stream(), found);
            }
        }
    }
}

fn guard_end(items: &[TokenTree]) -> usize {
    let rejection = items
        .iter()
        .position(|token| token.to_string() == "if")
        .expect("shared prefix rejection condition");
    items
        .iter()
        .enumerate()
        .skip(rejection)
        .find_map(|(index, token)| {
            matches!(token, TokenTree::Group(group) if group.delimiter() == Delimiter::Brace)
                .then_some(index)
        })
        .expect("shared prefix rejection block")
        + 1
}

fn branch_calls(tokens: TokenStream, calls: &mut Vec<String>) {
    let items: Vec<_> = tokens.into_iter().collect();
    for pair in items.windows(2) {
        if let (TokenTree::Ident(name), TokenTree::Group(args)) = (&pair[0], &pair[1])
            && args.delimiter() == Delimiter::Parenthesis
            && args.stream().to_string() == "bytes , caps , pos"
        {
            calls.push(name.to_string());
        }
    }
    for token in items {
        if let TokenTree::Group(group) = token {
            branch_calls(group.stream(), calls);
        }
    }
}

#[test]
fn marker_rejection_precedes_original_ordered_full_context_branch_calls() {
    let tokens = emitted(2, 6);
    let source = tokens.to_string();
    let mut groups = Vec::new();
    guarded_groups(tokens, &mut groups);
    assert!(!groups.is_empty(), "fixture must actually emit a guard");
    for items in groups {
        let end = guard_end(&items);
        let guard: TokenStream = items[..end].iter().cloned().collect();
        let guard = guard.to_string();
        assert!(guard.contains("bytes . len () . min (pos . saturating_add (6))"));
        assert!(guard.contains("let mut prefix_end = pos"));
        assert!(guard.contains("while prefix_end < prefix_limit"));
        assert!(guard.contains("let ch = bytes [prefix_end] as char"));
        assert!(guard.contains("if ! ("));
        assert!(guard.contains("break"));
        assert!(guard.contains("prefix_end += 1"));
        assert!(guard.contains("if prefix_end - pos < 2"));
        assert!(
            guard
                .contains("bytes . get (prefix_end) != :: core :: option :: Option :: Some (& 45)")
        );
        assert!(!guard.contains("prefix . contains"));
        assert!(guard.contains("return :: core :: option :: Option :: None"));
        assert!(
            !guard.contains("caps"),
            "guard must not publish capture state"
        );
        assert!(
            !guard.contains("pos ="),
            "guard must not advance the cursor"
        );
        let body: TokenStream = items[end..].iter().cloned().collect();
        let mut calls = Vec::new();
        branch_calls(body.clone(), &mut calls);
        assert!(!calls.is_empty(), "guard presence is not match acceptance");
        // Every dispatch bucket must retain all three original alternatives,
        // in their emission order, with the original bytes/caps/pos arguments.
        assert_eq!(calls.len() % 3, 0, "{body}");
        for bucket in calls.chunks_exact(3) {
            let definitions: Vec<_> = bucket
                .iter()
                .map(|name| {
                    source
                        .find(&format!("fn {name} ("))
                        .expect("original function")
                })
                .collect();
            assert!(definitions.windows(2).all(|pair| pair[0] < pair[1]));
        }
        assert!(body.to_string().contains("Option :: Some (end)"));
    }
}

#[expect(
    clippy::panic,
    reason = "a missing or invalid test witness must fail explicitly"
)]
#[test]
fn execute_actual_guard_at_bounds_offsets_eof_and_malformed_prefixes() {
    let mut program = String::new();
    for (min, max) in [(1, 2), (2, 6), (2, 32), (32, 32)] {
        let mut groups = Vec::new();
        guarded_groups(emitted(min, max), &mut groups);
        let items = groups
            .first()
            .unwrap_or_else(|| panic!("bound {min}..={max} must really emit a guard"));
        let guard: TokenStream = items[..guard_end(items)].iter().cloned().collect();
        writeln!(
            program,
            "fn guard_{min}_{max}(bytes: &[u8], pos: usize) -> Option<()> {{
                {guard}
                Some(())
            }}"
        )
        .expect("guard harness");
    }
    program.push_str(
        "fn main() {
          let guards: &[(usize, usize, fn(&[u8], usize) -> Option<()>)] = &[
            (1,2,guard_1_2), (2,6,guard_2_6),
            (2,32,guard_2_32), (32,32,guard_32_32)];
          for &(min,max,guard) in guards {
            for length in 0..=max+1 {
              for offset in 0..=3 {
                for suffix in [b\"\".as_slice(), b\"-\", b\"-hs33\", b\"x-hs33\", b\"--hs33\"] {
                  let mut bytes = vec![255;offset];
                  bytes.extend(vec![b'7';length]); bytes.extend(suffix);
                  let expected = (min..=max).any(|n|
                    bytes.get(offset..offset+n).is_some_and(|run|
                      run.iter().all(u8::is_ascii_digit))
                    && bytes.get(offset+n) == Some(&b'-'));
                  assert_eq!(guard(&bytes,offset).is_some(),expected);
                  if (min..=max).contains(&length) && suffix.first()==Some(&b'-') {
                    assert!(guard(&bytes,offset).is_some(), \"valid prefix rejected\");
                  }
                }
              }
            }
            for pos in [0,1,3,usize::MAX-1,usize::MAX] {
              assert!(guard(&[],pos).is_none());
            }
          }
          assert!(guard_2_6(b\"12x-A\",0).is_none(), \"malformed in-window run must reject once\");
          assert!(guard_2_6(b\"12xA\",0).is_none());
          assert!(guard_2_6(b\"1234567-A\",0).is_none());
          assert!(guard_2_6(b\"1--A\",0).is_none());
        }",
    );
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/marker-window-phase33")
        .join(process::id().to_string());
    fs::create_dir_all(&dir).expect("guard output directory");
    let source = dir.join("guard.rs");
    let binary = dir.join("guard");
    fs::write(&source, program).expect("generated guard harness");
    let output = Command::new("rustc")
        .arg("--edition=2024")
        .arg(&source)
        .arg("-o")
        .arg(&binary)
        .output()
        .expect("compile actual emitted guard");
    assert!(output.status.success(), "{output:?}");
    let output = Command::new(binary)
        .output()
        .expect("execute emitted guard");
    assert!(output.status.success(), "{output:?}");
    fs::remove_dir_all(dir).expect("remove successful guard harness");
}

#[test]
fn exact_one_is_normalized_but_not_misreported_as_a_guard_execution() {
    let mut groups = Vec::new();
    guarded_groups(emitted(1, 1), &mut groups);
    assert!(
        groups.is_empty(),
        "exact-one unit needs no shared run guard"
    );
}
