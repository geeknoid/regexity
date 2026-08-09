use super::batch_input::BatchInput;
use super::diagnostics::{blame, compile_error_at};
use super::flags::{
    apply_flag, apply_set_flag, resolve_dialect, resolve_forced_backend, resolve_forced_operation,
};
use super::macro_input::MacroInput;
use super::regex_set_input::RegexSetInput;
use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::quote;
use regexity_macros_impl::{CompileErrorKind, RegexBatchBuilder, RegexBuilder, RegexSetBuilder};
use syn::LitStr;
/// The body of [`regex!`](crate::regex), over `proc_macro2` tokens so it is callable
/// outside a macro expansion.
pub(super) fn regex_impl(input: TokenStream2) -> TokenStream2 {
    let declaration = match syn::parse2::<MacroInput>(input) {
        Ok(parsed) => parsed,
        Err(e) => return e.to_compile_error(),
    };
    let builder = match configure(&declaration) {
        Ok(builder) => builder,
        Err(ts) => return ts,
    };
    match builder.build() {
        Ok(ts) => ts,
        Err(e) => compile_error_at(
            blame(&e, declaration.pattern.span()),
            &format!("regex compile error: {e}"),
        ),
    }
}

/// Turn one parsed declaration into the builder that compiles it.
///
/// Shared by [`regex!`](crate::regex) and [`regexes!`](crate::regexes) so that a member of a
/// batch is configured by the same code, from the same grammar, as the same
/// declaration written on its own -- which is what makes a one-member batch and
/// a lone `regex!` the same compilation rather than two that merely agree.
fn configure(declaration: &MacroInput) -> Result<RegexBuilder, TokenStream2> {
    let MacroInput {
        attrs,
        vis,
        name,
        pattern,
        flags,
        dialect,
        force_backend,
        force_operation,
    } = declaration;
    let mut builder = RegexBuilder::new(name.to_string(), pattern.value())
        .visibility(quote! { #vis })
        .attributes(quote! { #( #attrs )* });
    if let Some(ident) = dialect {
        builder = builder.dialect(resolve_dialect(ident).map_err(|e| e.to_compile_error())?);
    }
    if let Some(ident) = force_backend {
        builder =
            builder.force_backend(resolve_forced_backend(ident).map_err(|e| e.to_compile_error())?);
    }
    if let Some(ident) = force_operation {
        let (operation, backend) =
            resolve_forced_operation(ident).map_err(|e| e.to_compile_error())?;
        builder = builder.force_operation_backend(operation, backend);
    }
    for flag in flags {
        builder = apply_flag(builder, flag).map_err(|e| e.to_compile_error())?;
    }
    Ok(builder)
}

/// The body of [`regexes!`](crate::regexes), over `proc_macro2` tokens so it is
/// callable outside a macro expansion.
pub(super) fn regexes_impl(input: TokenStream2) -> TokenStream2 {
    let BatchInput { declarations } = match syn::parse2::<BatchInput>(input) {
        Ok(parsed) => parsed,
        Err(e) => return e.to_compile_error(),
    };

    let mut batch = RegexBatchBuilder::new();
    for declaration in &declarations {
        match configure(declaration) {
            Ok(builder) => batch = batch.member(builder),
            Err(ts) => return ts,
        }
    }
    match batch.build() {
        Ok(ts) => ts,
        Err(e) => {
            // The builder knows *which* member failed but holds no spans; the
            // declarations are here and hold nothing else. Putting the two
            // together is what points `rustc` at the pattern the author wrote
            // rather than at the whole invocation.
            let span = declarations
                .get(e.index())
                .map_or_else(Span::call_site, |declaration| {
                    blame(e.error(), declaration.pattern.span())
                });
            compile_error_at(span, &format!("regexes compile error: {e}"))
        }
    }
}

/// The body of [`regex_set!`](crate::regex_set), over `proc_macro2` tokens so it is
/// callable outside a macro expansion.
pub(super) fn regex_set_impl(input: TokenStream2) -> TokenStream2 {
    let RegexSetInput {
        attrs,
        vis,
        name,
        patterns,
        flags,
        dialect,
    } = match syn::parse2::<RegexSetInput>(input) {
        Ok(parsed) => parsed,
        Err(e) => return e.to_compile_error(),
    };

    let pats: Vec<String> = patterns.iter().map(LitStr::value).collect();
    // Configuring the builder is done through a closure because the error path
    // needs to do it a second time, one pattern at a time; see below.
    let configure = |pats: Vec<String>| -> Result<RegexSetBuilder, TokenStream2> {
        let mut builder = RegexSetBuilder::new(name.to_string(), pats)
            .visibility(quote! { #vis })
            .attributes(quote! { #( #attrs )* });
        if let Some(ident) = &dialect {
            builder = builder.dialect(resolve_dialect(ident).map_err(|e| e.to_compile_error())?);
        }
        for flag in &flags {
            builder = apply_set_flag(builder, flag).map_err(|e| e.to_compile_error())?;
        }
        Ok(builder)
    };
    let builder = match configure(pats) {
        Ok(builder) => builder,
        Err(ts) => return ts,
    };
    match builder.build() {
        Ok(ts) => ts,
        Err(e) => {
            // A set's builder reports *that* a pattern was rejected, not which
            // one, so the offending literal has to be found by re-running the
            // build over each pattern alone -- cheap, because it only happens on
            // the way to failing the compile. Only a parse error is worth
            // attributing: an options error fails for every pattern equally, and
            // pinning it on the first one would name an innocent literal.
            let culprit = (e.kind() == CompileErrorKind::Parse)
                .then(|| {
                    patterns.iter().find_map(|lit| {
                        let alone = configure(vec![lit.value()]).ok()?;
                        alone.build().is_err().then(|| lit.span())
                    })
                })
                .flatten()
                .unwrap_or_else(Span::call_site);
            compile_error_at(culprit, &format!("regex_set compile error: {e}"))
        }
    }
}
