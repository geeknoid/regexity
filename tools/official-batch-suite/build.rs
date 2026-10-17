use quote::ToTokens;
use std::{env, fmt::Write as _, fs, path::PathBuf};

pub fn original_items(source: &str) -> String {
    let parsed = syn::parse_file(source).expect("parse original native callbacks");
    let mut output = String::new();
    for mut item in parsed.items {
        match &mut item {
            syn::Item::Macro(item)
                if item.mac.path.is_ident("main")
                    || item.mac.path.is_ident("library_benchmark_group") =>
            {
                continue;
            }
            syn::Item::Use(item) if item.to_token_stream().to_string().contains("gungraun") => {
                continue;
            }
            syn::Item::Fn(item) => item
                .attrs
                .retain(|attribute| !attribute.path().is_ident("library_benchmark")),
            _ => {}
        }
        writeln!(output, "{}", item.into_token_stream()).expect("format original AST");
    }
    output
}

fn literal_source(benches: &std::path::Path) -> String {
    let path = benches.join("literal_set.rs");
    let parsed = syn::parse_file(&fs::read_to_string(path).expect("literal benchmark"))
        .expect("parse original literal benchmark");
    let mut callbacks = Vec::new();
    for item in parsed.items {
        if let syn::Item::Fn(mut function) = item
            && function.sig.ident == "dictionary"
        {
            assert_eq!(function.attrs.len(), 1, "one original benchmark attribute");
            assert_eq!(
                function.attrs[0].path().to_token_stream().to_string(),
                "metabench :: benchmark"
            );
            function.attrs = vec![syn::parse_quote!(
                #[library_benchmark(setup = shared_literal_set_input)]
            )];
            callbacks.push(function.into_token_stream().to_string());
        }
    }
    assert_eq!(
        callbacks.len(),
        1,
        "exactly one original unpaired dictionary arm"
    );
    format!(
        "use gungraun::prelude::*;\nuse std::hint::black_box;\n{}\n{}\n{}\n\
         library_benchmark_group!(name = dictionary_group, benchmarks = [dictionary]);\n\
         main!(config = instruction_config(), library_benchmark_groups = dictionary_group);\n",
        fs::read_to_string(benches.join("literal_set_suite.rs")).expect("literal setup"),
        fs::read_to_string(benches.join("gungraun_config.rs")).expect("original configuration"),
        callbacks[0],
    )
}

fn main() {
    let package = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest"));
    let root = package
        .parent()
        .and_then(|path| path.parent())
        .expect("root");
    let benches = root.join("crates/regexity/benches");
    for name in [
        "batch_economics.rs",
        "literal_set.rs",
        "literal_set_suite.rs",
        "gungraun_config.rs",
    ] {
        println!("cargo:rerun-if-changed={}", benches.join(name).display());
    }
    for key in ["BATCH_SUITE_KIND", "BATCH_NATIVE_SOURCE", "BATCH_SIZE"] {
        println!("cargo:rerun-if-env-changed={key}");
    }
    let kind = env::var("BATCH_SUITE_KIND").unwrap_or_else(|_| "literal".to_owned());
    let native = match kind.as_str() {
        "batch" => {
            let path = PathBuf::from(env::var_os("BATCH_NATIVE_SOURCE").expect("native source"));
            println!("cargo:rerun-if-changed={}", path.display());
            fs::read_to_string(path).expect("actual generated native Rust")
        }
        "literal" => literal_source(&benches),
        _ => panic!("unknown original suite"),
    };
    let mut oracle = original_items(&native);
    // The oracle is a different executable; it never warms the measured process.
    oracle.push_str(
        "pub fn oracle_records() -> Vec<serde_json::Value> {\nlet mut records = Vec::new();\n",
    );
    if kind == "batch" {
        let size: usize = env::var("BATCH_SIZE")
            .expect("batch size")
            .parse()
            .expect("size");
        assert!([1, 2, 5, 10, 25, 100].contains(&size));
        for index in 0..size {
            writeln!(
                oracle,
                "{{ let input = setup_{index}(); \
                 let actual = regexity_{index}(input); \
                 let reference = reference_{index}(input); \
                 assert_eq!(actual, reference, \"original member oracle\"); \
                 records.push(serde_json::json!({{\
                 \"member\": {index}, \"regexity\": actual, \"reference\": reference,\
                 \"pattern\": input.reference.as_str(), \"input_bytes\": input.haystack.len(),\
                 \"input_sha256\": crate::input_hash(input.haystack.as_bytes()),\
                 \"iterations\": 1, \"reference_status\": \"original_regex_arm\" }})); }}"
            )
            .expect("format original member oracle");
        }
    } else {
        oracle.push_str(
            "let input = shared_literal_set_input();\n\
             let actual = dictionary(input);\n\
             records.push(serde_json::json!({\
             \"member\": 0, \"regexity\": actual, \"reference\": null,\
             \"input_bytes\": input.haystack.len(),\
             \"input_sha256\": crate::input_hash(input.haystack.as_bytes()),\
             \"iterations\": 1, \"reference_status\": \"missing_original_reference\" }));\n",
        );
    }
    oracle.push_str("records\n}\n");
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("output"));
    fs::write(out.join("native.rs"), native).expect("write original native Rust");
    // The original configuration is used only by the Gungraun executable.
    let mut parsed = syn::parse_file(&oracle).expect("parse oracle");
    parsed.items.retain(|item| {
        !matches!(item, syn::Item::Fn(function) if function.sig.ident == "instruction_config")
    });
    fs::write(
        out.join("oracle.rs"),
        parsed.into_token_stream().to_string(),
    )
    .expect("write separate-process oracle AST");
}
