//! Compile the actual emitted expressions, including their const-evaluation types.

use std::env;
use std::fs;

use std::io::Write;
use std::process::{Command, Stdio};

use proc_macro2::{Delimiter, Literal, TokenStream, TokenTree};
use quote::{format_ident, quote};

use super::{Dfa, emit_transitions, select_acceleration};
use std::array;
use std::iter;

fn acceleration_table(exits: &[Vec<u8>], start: u16) -> Dfa {
    let mut trans = vec![0; 256];
    for (index, bytes) in exits.iter().enumerate() {
        let state = u16::try_from(index + 1)
            .expect("test fixture must compile or produce the expected match");
        let mut row = vec![state; 256];
        for &byte in bytes {
            row[usize::from(byte)] = 0;
        }
        trans.extend(row);
    }
    Dfa {
        byte_classes: array::from_fn(|byte| byte as u8),
        class_count: 256,
        trans,
        eoi_match: vec![false; exits.len() + 1],
        starts: array::from_fn(|_| start),
        literal_start: false,
    }
}

#[test]
fn acceleration_counts_shared_classes_and_flagged_self_transitions() {
    let mut classes = [0; 256];
    for byte in [b'a', b'b', 127, 255] {
        classes[usize::from(byte)] = 1;
    }
    let flag = regexity_core::dfa::DFA_MATCH_FLAG;
    let dfa = Dfa {
        byte_classes: classes,
        class_count: 2,
        trans: vec![0, 0, 1, 1 | flag, 2, 2 | flag],
        eoi_match: vec![false; 3],
        starts: [2; 4],
        literal_start: false,
    };
    assert_eq!(
        select_acceleration(&dfa, &[]),
        Some((2, vec![b'a', b'b', 127], true))
    );
}

#[test]
fn acceleration_preserves_global_priority_and_last_ties() {
    let dfa = acceleration_table(&[(b'a'..=b'f').collect(), vec![b'z'], vec![b'x']], 0);
    assert_eq!(select_acceleration(&dfa, &[]), Some((3, vec![b'x'], false)));
    let dfa = acceleration_table(&[vec![b'a'], vec![b'z']], 2);
    assert_eq!(select_acceleration(&dfa, &[]), Some((2, vec![b'z'], false)));
    let high: Vec<_> = iter::once(b'a').chain(128..=255).collect();
    let dfa = acceleration_table(&[high, vec![b'z']], 1);
    assert_eq!(select_acceleration(&dfa, &[]), Some((2, vec![b'z'], false)));
}

#[test]
fn acceleration_preserves_range_ranking_and_partial_high_bytes() {
    let dfa = acceleration_table(
        &[
            vec![b'a', b'b', b'c', b'x', b'y', b'z'],
            (b'd'..=b'i').collect(),
            [b'j', b'k', b'l', b'm', b'n', b'o', 128].to_vec(),
        ],
        0,
    );
    assert_eq!(
        select_acceleration(&dfa, &[]),
        Some((2, (b'd'..=b'i').collect(), false))
    );
    let dfa = acceleration_table(&[vec![b'a', 128]], 0);
    assert_eq!(select_acceleration(&dfa, &[]), Some((1, vec![b'a'], true)));
    let dfa = acceleration_table(
        &[vec![], (0..128).collect(), (0..18).step_by(2).collect()],
        0,
    );
    assert_eq!(select_acceleration(&dfa, &[]), None);
}

#[test]
fn dense_transition_encoding_preserves_every_byte() {
    for transitions in [
        Vec::new(),
        vec![u16::MAX],
        vec![0; 255],
        (0..256).collect(),
        (0..256).map(|index| index % 2).collect(),
        (0..256).map(|index| index / 2).collect(),
        // One more run than the half-dense cutoff permits.
        (0..252)
            .map(|index| index / 4)
            .chain([63, 64, 64, 64])
            .collect(),
    ] {
        let bytes = transitions
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect::<Vec<_>>();
        let bytes = Literal::byte_string(&bytes);
        assert_eq!(
            emit_transitions(&transitions, &quote!(::regexity)).to_string(),
            quote!(::regexity::decode_u16s(#bytes)).to_string(),
            "dense fallback must preserve its existing little-endian decoder"
        );
    }
}

#[test]
fn sparse_transition_expressions_compile_and_roundtrip() {
    let mut constants = Vec::new();
    let mut checks = Vec::new();
    for (index, transitions) in [
        vec![0; 256],
        vec![1; 256],
        vec![u16::MAX; 256],
        [vec![0; 80], vec![0x1234; 96], vec![u16::MAX; 80]].concat(),
        [vec![7; 128], vec![0; 128], vec![7; 128]].concat(),
        [vec![0; 255], vec![u16::MAX]].concat(),
        [vec![u16::MAX], vec![0; 255]].concat(),
        // Exactly half the dense byte count, with distinct adjacent runs.
        (0..256).map(|index| index / 4).collect(),
        vec![0x1234; usize::from(u16::MAX)],
        vec![u16::MAX; usize::from(u16::MAX) + 1],
    ]
    .into_iter()
    .enumerate()
    {
        let expression = emit_transitions(&transitions, &quote!(::regexity));
        assert!(
            expression.to_string().contains("let encoded"),
            "case {index} must exercise run expansion"
        );
        let name = format_ident!("TABLE_{index}");
        let len = Literal::usize_unsuffixed(transitions.len());
        let expected = transitions.iter().copied().map(Literal::u16_suffixed);
        constants.push(quote! {
            const #name: [u16; #len] = #expression;
        });
        checks.push(quote! {
            assert_eq!(#name.as_slice(), &[#(#expected),*]);
        });
    }
    let mut large = vec![0; 2_000_000];
    large[1_000_000] = 7;
    let expression = emit_transitions(&large, &quote!(::regexity));
    constants.push(quote! {
        const LARGE_SPARSE: [u16; 2_000_000] = #expression;
    });
    checks.push(quote! {
        let mut expected = vec![0; 2_000_000];
        expected[1_000_000] = 7;
        assert_eq!(LARGE_SPARSE.as_slice(), expected.as_slice());
    });
    let large: Vec<_> = (0..2_000_000)
        .map(|index| u16::try_from(index % 65_536).expect("bounded transition value"))
        .collect();
    let expression = emit_transitions(&large, &quote!(::regexity));
    constants.push(quote! {
        const LARGE_DENSE: [u16; 2_000_000] = #expression;
    });
    checks.push(quote! {
        let expected: Vec<_> = (0..2_000_000)
            .map(|index| u16::try_from(index % 65_536).expect("bounded transition value"))
            .collect();
        assert_eq!(LARGE_DENSE.as_slice(), expected.as_slice());
    });
    let runtime: TokenStream = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../regexity_core/src/dfa.rs"
    ))
    .parse()
    .expect("runtime source tokenizes");
    let runtime: Vec<_> = runtime.into_iter().collect();
    let start = runtime
        .windows(2)
        .position(|tokens| {
            matches!(tokens, [TokenTree::Ident(keyword), TokenTree::Ident(name)]
                if keyword == "fn" && name == "decode_u16s")
        })
        .expect("production transition decoder exists");
    let end = runtime[start..]
        .iter()
        .position(|token| {
            matches!(token, TokenTree::Group(group) if group.delimiter() == Delimiter::Brace)
        })
        .expect("production transition decoder has a body");
    let decoder = &runtime[start..=start + end];
    let source = quote! {
        extern crate self as regexity;
        pub const #(#decoder)*
        #(#constants)*
        fn main() {
            #(#checks)*
        }
    };
    let binary = env::current_exe()
        .expect("current test binary")
        .with_file_name(format!("dfa-transition-roundtrip-{}", std::process::id()));
    let mut compiler = Command::new(env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
        .args([
            "--edition=2024",
            "--crate-name=dfa_transition_roundtrip",
            "-Dwarnings",
            "-o",
        ])
        .arg(&binary)
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start rustc for emitted transition expressions");
    compiler
        .stdin
        .take()
        .expect("piped compiler input")
        .write_all(source.to_string().as_bytes())
        .expect("write emitted transition expressions");
    let compilation = compiler.wait_with_output().expect("wait for rustc");
    assert!(
        compilation.status.success(),
        "generated const expressions must compile: {}",
        String::from_utf8_lossy(&compilation.stderr)
    );
    let execution = Command::new(&binary).output();
    fs::remove_file(&binary).expect("remove generated transition test binary");
    let execution = execution.expect("execute emitted transition tables");
    assert!(
        execution.status.success(),
        "generated tables must equal the original transitions: {}",
        String::from_utf8_lossy(&execution.stderr)
    );
}
