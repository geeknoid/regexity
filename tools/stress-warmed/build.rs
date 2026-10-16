use quote::ToTokens;
use std::{env, fs, path::PathBuf};

fn main() {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest directory"))
        .parent()
        .and_then(|path| path.parent())
        .expect("repository root")
        .to_owned();
    let benches = root.join("crates/regexity/benches");
    let source = benches.join("stress_gungraun.rs");
    let parsed = syn::parse_file(&fs::read_to_string(&source).expect("original stress source"))
        .expect("parse original stress benchmark");
    let mut generated = String::new();
    for mut item in parsed.items {
        match &mut item {
            syn::Item::Macro(_) => continue,
            syn::Item::Use(item) if item.to_token_stream().to_string().contains("gungraun") => {
                continue;
            }
            syn::Item::Mod(item) => {
                let filename = match item.ident.to_string().as_str() {
                    "first" => "stress_suite.rs",
                    "second" => "stress2_suite.rs",
                    "third" => "stress3_suite.rs",
                    _ => panic!("unexpected original stress module"),
                };
                let path = benches.join(filename);
                let suite = syn::parse_file(&fs::read_to_string(&path).expect("original suite"))
                    .expect("parse original stress suite");
                item.content = Some((syn::token::Brace::default(), suite.items));
                println!("cargo:rerun-if-changed={}", path.display());
            }
            syn::Item::Struct(item) => item.vis = syn::parse_quote!(pub),
            syn::Item::Fn(item) => {
                if [
                    "bench_regexity",
                    "bench_regex_crate",
                    "regexity_literal_set",
                    "regex_crate_literal_set",
                ]
                .iter()
                .any(|name| item.sig.ident == *name)
                {
                    item.vis = syn::parse_quote!(pub);
                }
                item.attrs.retain(|attribute| {
                    !attribute.path().segments.first().is_some_and(|segment| {
                        segment.ident == "library_benchmark"
                            || segment.ident == "benches"
                            || segment.ident == "bench"
                    })
                });
            }
            _ => {}
        }
        generated.push_str(&item.into_token_stream().to_string());
        generated.push('\n');
    }
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").expect("build output")).join("original_functions.rs"),
        generated,
    )
    .expect("write original benchmark tokens");
    println!("cargo:rerun-if-changed={}", source.display());
    println!("cargo:rustc-env=REGEXITY_SOURCE_ROOT={}", root.display());
}
