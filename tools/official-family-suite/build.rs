use std::{env, fs, path::PathBuf};
use quote::{ToTokens, quote};
use syn::{parse::Parser, visit::Visit};

#[derive(Default)]
struct OperationCall {
    calls: Vec<syn::ExprMethodCall>,
}

impl<'ast> Visit<'ast> for OperationCall {
    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        if ["count", "find", "captures", "is_match"]
            .iter()
            .any(|name| call.method == name)
        {
            self.calls.push(call.clone());
        }
        syn::visit::visit_expr_method_call(self, call);
    }
}

fn observation(call: &syn::ExprMethodCall) -> syn::Expr {
    match call.method.to_string().as_str() {
        "find" => syn::parse_quote! {
            serde_json::json!(#call.map(|m| [m.start(), m.end()]))
        },
        "captures" => syn::parse_quote! {
            serde_json::json!(#call.map(|captures| (0..captures.len())
                .map(|index| captures.get(index).map(|m| [m.start(), m.end()]))
                .collect::<Vec<_>>()))
        },
        "count" | "is_match" => syn::parse_quote!(serde_json::json!(#call)),
        other => panic!("unsupported original operation `{other}`"),
    }
}

fn full_observations(source: &str) -> String {
    let file = syn::parse_file(source).expect("original P12 AST");
    let mut arms = Vec::<syn::Arm>::new();
    for item in file.items {
        let syn::Item::Static(item) = item else { continue };
        if item.ident != "CASES" && item.ident != "LITERAL_MISS_HOLDOUTS" {
            continue;
        }
        let syn::Expr::Reference(reference) = *item.expr else {
            panic!("original case table must be a referenced array");
        };
        let syn::Expr::Array(array) = *reference.expr else {
            panic!("original case table must be an array");
        };
        for case in array.elems {
            let (name, selected, forced) = match case {
                syn::Expr::Macro(case) => {
                    let method: syn::Ident = if case.mac.path.is_ident("primary_case") {
                        syn::parse_quote!(find)
                    } else {
                        assert!(case.mac.path.is_ident("count_case"));
                        syn::parse_quote!(count)
                    };
                    let args = syn::punctuated::Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated
                        .parse2(case.mac.tokens).expect("original case macro arguments");
                    let name = args[0].clone();
                    let selected = &args[args.len() - 2];
                    let forced = &args[args.len() - 1];
                    (name, syn::parse_quote!(#selected.#method(text)),
                        syn::parse_quote!(#forced.#method(text)))
                }
                syn::Expr::Struct(case) => {
                    let field = |name: &str| {
                        &case.fields.iter().find(|field| {
                            matches!(&field.member, syn::Member::Named(member) if member == name)
                        }).expect("original Case field").expr
                    };
                    let call = |name| {
                        let mut visitor = OperationCall::default();
                        visitor.visit_expr(field(name));
                        assert_eq!(visitor.calls.len(), 1, "unique original operation");
                        visitor.calls.remove(0)
                    };
                    (field("name").clone(), call("selected"), call("forced"))
                }
                _ => panic!("unsupported original case declaration"),
            };
            assert_eq!(selected.method, forced.method, "same selected/forced operation");
            let operation = match selected.method.to_string().as_str() {
                "count" => "Count",
                "find" => "Find",
                "captures" => "Captures",
                "is_match" => "IsMatch",
                other => panic!("unknown operation `{other}`"),
            };
            let selected = observation(&selected);
            let forced = observation(&forced);
            arms.push(syn::parse_quote! {
                #name => {
                    let selected = #selected;
                    let forced = #forced;
                    assert_eq!(selected, forced, "full selected/forced native observations");
                    serde_json::json!({
                        "operation": #operation, "selected": selected, "forced": forced
                    })
                }
            });
        }
    }
    assert_eq!(arms.len(), 79, "complete core and literal-miss controls");
    quote! {
        fn observe_original(name: &str, text: &str) -> serde_json::Value {
            match name {
                #(#arms,)*
                other => panic!("unknown original observation `{other}`"),
            }
        }
    }.to_token_stream().to_string()
}

fn main() {
    println!("cargo:rustc-check-cfg=cfg(family_p12)");
    println!("cargo:rerun-if-env-changed=OFFICIAL_FAMILY_TARGET");
    let target = env::var("OFFICIAL_FAMILY_TARGET").expect("OFFICIAL_FAMILY_TARGET is required");
    assert!(
        matches!(
            target.as_str(),
            "count_family_attribution" | "p12_family_attribution" | "pike_count_attribution"
        ),
        "unknown official family target"
    );
    let source_path = format!("../../crates/regexity/benches/{target}.rs");
    let adapter_path = format!("src/{target}.rs");
    println!("cargo:rerun-if-changed={source_path}");
    println!("cargo:rerun-if-changed={adapter_path}");
    let source = fs::read_to_string(&source_path).expect("original benchmark source");
    // Keep declarations, closures, materializers and named boundaries verbatim.
    // Only crate-level attributes/docs cannot occur inside the generated module.
    let source = &source[source.find("use regexity::").expect("original imports")..];
    let adapter = fs::read_to_string(adapter_path).expect("target adapter");
    let (body, tests) = source
        .find("\n#[cfg(test)]")
        .map_or((source, ""), |at| source.split_at(at));
    let generated = format!(
        "#[allow(dead_code, reason = \"original CLI and compiler jobs remain inventoried\")]\n\
         pub mod native {{\n{body}\n{adapter}\n{tests}\n}}\n"
    );
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    fs::write(output.join("native.rs"), generated).expect("write native source adapter");
    if target == "p12_family_attribution" {
        println!("cargo:rustc-cfg=family_p12");
        fs::write(output.join("observations.rs"), full_observations(source))
            .expect("write separate-process full native observations");
    }
}
