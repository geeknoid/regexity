use quote::ToTokens;
use std::{env, fs, path::PathBuf};

fn main() {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest directory"))
        .parent()
        .and_then(|path| path.parent())
        .expect("repository root")
        .to_owned();
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("build output"));
    let names = [
        "Prepared",
        "all_scenarios",
        "prepare",
        "setup_regexity",
        "setup_reference",
        "bench_regexity",
        "bench_regex_crate",
        "setup_binary",
        "bench_regexity_binary",
        "bench_regex_crate_binary",
    ];
    let performance = root.join("crates/regexity/benches/performance.rs");
    let parsed = syn::parse_file(&fs::read_to_string(&performance).expect("performance source"))
        .expect("parse original performance benchmark");
    let mut generated = String::new();
    let mut selected = 0;
    for mut item in parsed.items {
        match &mut item {
            syn::Item::Struct(item) if names.iter().any(|name| item.ident == *name) => {}
            syn::Item::Fn(item) if names.iter().any(|name| item.sig.ident == *name) => {
                item.attrs.retain(|attribute| {
                    !attribute.path().segments.first().is_some_and(|segment| {
                        segment.ident == "metabench"
                            || segment.ident == "benches"
                            || segment.ident == "bench"
                    })
                });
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
        "original performance interface changed"
    );
    fs::write(out.join("performance.rs"), generated).expect("write original performance tokens");

    let regime = root.join("crates/regexity/benches/regime_matrix.rs");
    let parsed = syn::parse_file(&fs::read_to_string(&regime).expect("regime source"))
        .expect("parse original regime benchmark");
    let mut generated = String::new();
    let mut loop_body = None;
    for item in parsed.items {
        if let syn::Item::Fn(function) = &item
            && function.sig.ident == "main"
        {
            let statements = &function.block.stmts;
            let start = statements
                .iter()
                .position(|statement| {
                    statement.to_token_stream().to_string() == "let mut got = 0 ;"
                })
                .expect("original regime accumulator");
            let body = &statements[start..start + 2];
            assert!(
                matches!(&body[1], syn::Stmt::Expr(syn::Expr::ForLoop(_), _)),
                "original native repetition loop"
            );
            loop_body = Some(quote::quote! {
                fn original_loop(pattern: &PatternCase, reference: &regex::Regex,
                                 text: &String, engine: &String, repetitions: usize) -> usize {
                    #(#body)*
                    got
                }
            });
            continue;
        }
        if let syn::Item::Use(import) = &item
            && import
                .to_token_stream()
                .to_string()
                .contains("regexity_macros_impl")
        {
            continue;
        }
        generated.push_str(&item.into_token_stream().to_string());
        generated.push('\n');
    }
    generated.push_str(&loop_body.expect("original regime main loop").to_string());
    fs::write(out.join("regime.rs"), generated).expect("write original regime tokens");
    for source in [performance, regime] {
        println!("cargo:rerun-if-changed={}", source.display());
    }
    println!("cargo:rustc-env=REGEXITY_SOURCE_ROOT={}", root.display());
}
