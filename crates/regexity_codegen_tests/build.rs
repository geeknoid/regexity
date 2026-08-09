//! The build script the crate-level documentation describes, run for real.
//!
//! `crates/regexity/src/lib.rs` tells a user to call [`RegexBuilder`], write the
//! resulting tokens to `$OUT_DIR` and `include!` them. Until this crate existed
//! that was prose: the snippet was marked `ignore`, so no build ever type-checked
//! it, and the only thing exercising the `codegen` feature end to end was a size
//! gate that never `include!`s what it emits.
//!
//! What this catches that nothing else does is the *seam*. `RegexBuilder::build`
//! returning tokens that parse is not the same claim as those tokens compiling
//! when dropped into a foreign crate: a generated `::regexity::` path that does
//! not resolve, a helper that is `#[doc(hidden)]` but not actually re-exported,
//! or a `use` the emitter assumes is in scope would all pass every test in the
//! estate and fail here, at `cargo build`.
#![expect(
    clippy::panic,
    reason = "build script: a panic naming the file is the only report available"
)]

use std::env;
use std::fs;
use std::path::PathBuf;

use regexity::proc_macro2::TokenStream;
use regexity::{Dialect, RegexBuilder, RegexSetBuilder};

/// Patterns representative of what a build script generates from data: an
/// identifier scanner, a case-insensitive keyword, a class repeat and a
/// dialect-specific construct that the default dialect would reject.
fn matchers() -> Vec<TokenStream> {
    let ident = RegexBuilder::new("Ident", r"[A-Za-z_][A-Za-z0-9_]*")
        .build()
        .expect("Ident must compile");

    let greeting = RegexBuilder::new("Greeting", r"hello|hi|hey")
        .case_insensitive(true)
        .build()
        .expect("Greeting must compile");

    let number = RegexBuilder::new("Number", r"-?\d+(?:\.\d+)?")
        .build()
        .expect("Number must compile");

    // A lookbehind: rejected by the default `Rust` dialect, so this also proves
    // the builder's dialect selection survives the round trip into real code.
    let after_space = RegexBuilder::new("AfterSpace", r"(?<=\s)\w+")
        .dialect(Dialect::DotNet)
        .build()
        .expect("AfterSpace must compile");

    let tokens = RegexSetBuilder::new("Tokens", [r"\d+", r"[a-z]+", r"\s+"])
        .build()
        .expect("Tokens must compile");

    vec![ident, greeting, number, after_space, tokens]
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    let mut source = String::new();
    for tokens in matchers() {
        // Formatting is optional for correctness and load-bearing for anyone who
        // has to read a build failure in generated code, which is the situation
        // this crate exists to make possible.
        let file: syn::File = syn::parse2(tokens).expect("generated tokens must parse as a file");
        source.push_str(&prettyplease::unparse(&file));
        source.push('\n');
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR is always set by cargo"));
    let path = out_dir.join("generated.rs");
    fs::write(&path, source).unwrap_or_else(|e| panic!("writing {}: {e}", path.display()));
}
