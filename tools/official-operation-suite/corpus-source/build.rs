use quote::{ToTokens, quote};
use std::{env, fs, path::PathBuf};

fn main() {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest"))
        .join("../../..")
        .canonicalize()
        .expect("checkout");
    let corpus = root.join("crates/regexity_bench_corpus");
    let path = corpus.join("build.rs");
    let source = syn::parse_file(&fs::read_to_string(&path).expect("original corpus generator"))
        .expect("original generator AST");
    let mut output = String::new();
    for item in source.items {
        match &item {
            syn::Item::Fn(function) if function.sig.ident == "main"
                || function.sig.ident == "try_compile_re2_shim" => {}
            syn::Item::Fn(function) if function.sig.ident == "crate_dir" => {
                let directory = corpus.to_str().expect("UTF-8 checkout");
                output.push_str(&quote! {
                    fn crate_dir() -> PathBuf { PathBuf::from(#directory) }
                }.to_string());
            }
            syn::Item::Macro(item) if item.mac.path.is_ident("include") => {
                let manifest = corpus.join("fixtures/manifest.rs");
                let manifest = manifest.to_str().expect("UTF-8 manifest");
                output.push_str(&quote!(include!(#manifest);).to_string());
            }
            _ => output.push_str(&item.to_token_stream().to_string()),
        }
    }
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").expect("output")).join("resolver.rs"),
        output,
    ).expect("write original fixture resolver AST");
    println!("cargo:rerun-if-changed={}", path.display());
    println!("cargo:rerun-if-changed={}", corpus.join("fixtures").display());
}
