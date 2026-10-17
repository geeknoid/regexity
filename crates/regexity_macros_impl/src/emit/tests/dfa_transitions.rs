//! Compile the actual emitted expressions, including their const-evaluation types.

use std::io::Write;
use std::process::{Command, Stdio};

use proc_macro2::Literal;
use quote::{format_ident, quote};

use super::emit_transitions;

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
            !expression.to_string().contains("decode_u16s"),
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
    let source = quote! {
        #(#constants)*
        fn main() {
            #(#checks)*
        }
    };
    let binary = std::env::current_exe()
        .expect("current test binary")
        .with_file_name(format!("dfa-transition-roundtrip-{}", std::process::id()));
    let mut compiler = Command::new(std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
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
    std::fs::remove_file(&binary).expect("remove generated transition test binary");
    let execution = execution.expect("execute emitted transition tables");
    assert!(
        execution.status.success(),
        "generated tables must equal the original transitions: {}",
        String::from_utf8_lossy(&execution.stderr)
    );
}
