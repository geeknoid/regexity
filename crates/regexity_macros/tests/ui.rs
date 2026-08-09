//! The macros' diagnostics, compiled as diagnostics.
//!
//! Everything else that tests `regex!` sees a `proc_macro2::TokenStream` and can
//! assert only that the words `compile_error` and some needle appear in it. A
//! token stream carries spans that nothing prints, so replacing every span with
//! `Span::call_site()` -- turning "error at your pattern" into "error somewhere
//! in this macro" -- is invisible to all of them. Here `rustc` renders the span
//! into the committed `.stderr`, so the underline is part of the assertion.
//!
//! Regenerate after an intentional change with `TRYBUILD=overwrite cargo test
//! -p regexity_macros --test ui`.

#[test]
fn ui() {
    trybuild::TestCases::new().compile_fail("tests/ui/*.rs");
}
