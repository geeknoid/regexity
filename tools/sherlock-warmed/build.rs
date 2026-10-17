use quote::ToTokens;
use std::{env, fs, path::PathBuf};

fn main() {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest directory"))
        .parent()
        .and_then(|path| path.parent())
        .expect("repository root")
        .to_owned();
    let source = root.join("crates/regexity/benches/sherlock.rs");
    let parsed = syn::parse_file(&fs::read_to_string(&source).expect("original Sherlock source"))
        .expect("parse original Sherlock benchmark");
    let names = [
        "RegexityInput",
        "ReferenceInput",
        "setup_regexity",
        "setup_reference",
        "bench_regexity",
        "bench_regex_crate",
    ];
    let mut generated = String::new();
    let mut selected = 0;
    for mut item in parsed.items {
        match &mut item {
            syn::Item::Struct(item) if names.iter().any(|name| item.ident == *name) => {
                item.vis = syn::parse_quote!(pub);
            }
            syn::Item::Fn(item) if names.iter().any(|name| item.sig.ident == *name) => {
                item.vis = syn::parse_quote!(pub);
                item.attrs.retain(|attribute| {
                    !attribute.path().segments.first().is_some_and(|segment| {
                        segment.ident == "metabench" || segment.ident == "benches"
                    })
                });
                if item.sig.ident == "bench_regexity" || item.sig.ident == "bench_regex_crate" {
                    let mut borrowed = item.clone();
                    borrowed.sig.ident = quote::format_ident!("{}_borrowed", item.sig.ident);
                    let syn::FnArg::Typed(argument) = borrowed
                        .sig
                        .inputs
                        .first_mut()
                        .expect("original benchmark input")
                    else {
                        panic!("original benchmark must have a typed input");
                    };
                    let input_type = &argument.ty;
                    argument.ty = syn::parse_quote!(&#input_type);
                    generated.push_str(&borrowed.into_token_stream().to_string());
                    generated.push('\n');
                }
            }
            _ => continue,
        }
        selected += 1;
        generated.push_str(&item.into_token_stream().to_string());
        generated.push('\n');
    }
    assert_eq!(
        selected,
        names.len(),
        "original benchmark interface changed"
    );
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").expect("build output")).join("original_functions.rs"),
        generated,
    )
    .expect("write original benchmark function tokens");
    println!("cargo:rerun-if-changed={}", source.display());
    println!("cargo:rustc-env=REGEXITY_SOURCE_ROOT={}", root.display());
}
