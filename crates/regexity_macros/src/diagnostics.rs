use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::quote_spanned;
use regexity_macros_impl::{CompileError, CompileErrorKind};
/// Where a rejected pattern's diagnostic should point.
///
/// A [`CompileErrorKind::Parse`] error is a complaint about the pattern text --
/// it even carries a character offset -- so it belongs on the string literal,
/// where the reader can see what was written. Everything else is a complaint
/// about the invocation as a whole (a flag that is not allowed here, a
/// combination of options that cannot be honoured) and belongs at the call
/// site, which is what `Span::call_site` gives.
pub(super) fn blame(error: &CompileError, pattern: Span) -> Span {
    if error.kind() == CompileErrorKind::Parse {
        pattern
    } else {
        Span::call_site()
    }
}

/// A `compile_error!` invocation carrying `span`, so `rustc` underlines the
/// offending source rather than the whole macro call.
pub(super) fn compile_error_at(span: Span, message: &str) -> TokenStream2 {
    quote_spanned! { span => ::core::compile_error!(#message); }
}
