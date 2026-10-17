use quote::{ToTokens, quote};
use std::{env, fs, path::PathBuf};

fn local_name(statement: &syn::Stmt) -> Option<&syn::Ident> {
    let syn::Stmt::Local(local) = statement else {
        return None;
    };
    let pattern = match &local.pat {
        syn::Pat::Type(pattern) => &*pattern.pat,
        pattern => pattern,
    };
    match pattern {
        syn::Pat::Ident(pattern) => Some(&pattern.ident),
        _ => None,
    }
}

fn main() {
    let backend = env::var_os("CARGO_FEATURE_BACKEND").is_some();
    let alternation = env::var_os("CARGO_FEATURE_ALTERNATION").is_some();
    assert_ne!(backend, alternation, "select exactly one original target");
    let (target, selector) = if backend {
        ("backend_attribution", "groups")
    } else {
        ("alternation_candidate_attribution", "branches")
    };
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest directory"))
        .parent()
        .and_then(|path| path.parent())
        .expect("repository root")
        .to_owned();
    let source = root.join(format!("crates/regexity/benches/{target}.rs"));
    let parsed = syn::parse_file(&fs::read_to_string(&source).expect("original target source"))
        .expect("parse original benchmark");
    let mut declarations = Vec::new();
    let mut main = None;
    for item in parsed.items {
        match &item {
            syn::Item::Fn(function) if function.sig.ident == "main" => {
                assert!(main.replace(function.clone()).is_none());
            }
            syn::Item::Use(import)
                if import.to_token_stream().to_string().contains("regexity_macros_impl") => {}
            _ => declarations.push(item),
        }
    }
    let statements = main.expect("original main").block.stmts;
    let start = statements
        .iter()
        .position(|statement| local_name(statement).is_some_and(|name| name == selector))
        .expect("original CLI selector");
    let reduction = statements
        .iter()
        .position(|statement| local_name(statement).is_some_and(|name| name == "got"))
        .expect("original native reduction");
    // Only the CLI's --empty subtraction branch is excluded from native setup.
    let empty = &statements[reduction - 1];
    assert!(
        empty.to_token_stream().to_string().contains("\"--empty\""),
        "original subtraction branch changed"
    );
    let setup = &statements[start..reduction - 1];
    let reduction = &statements[reduction];
    let syn::Stmt::Local(local) = reduction else {
        unreachable!("named reduction is a local");
    };
    assert!(
        matches!(
            local.init.as_ref().map(|init| &*init.expr),
            Some(syn::Expr::Match(_))
        ),
        "original engine reduction changed"
    );
    let (fields, names, reference_type) = if backend {
        (
            quote!(text: &'static str,),
            quote!(text,),
            quote!(regex::Regex),
        )
    } else {
        (
            quote!(hay: &'static [u8],),
            quote!(hay,),
            quote!(regex::bytes::Regex),
        )
    };
    let generated = quote! {
        #(#declarations)*

        pub struct Input {
            case: &'static Case,
            #fields
            reference: #reference_type,
            engine: &'static String,
        }

        fn prepare(args: &'static [String]) -> Input {
            #(#setup)*
            Input { case, #names reference, engine }
        }

        #[inline(never)]
        pub fn run(input: Input) -> usize {
            let Input { case, #names reference, engine } = input;
            #reduction
            got
        }
    };
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("build output"));
    fs::write(output.join("original.rs"), generated.to_string()).expect("write original AST");
    println!("cargo:rerun-if-changed={}", source.display());
    println!("cargo:rustc-env=REGEXITY_OFFICIAL_TARGET={target}");
}
