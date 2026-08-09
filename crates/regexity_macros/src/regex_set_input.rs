use super::trailing_args::{TrailingArgs, parse_trailing_args};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{Attribute, Ident, LitStr, Token, Visibility, bracketed};
pub(super) struct RegexSetInput {
    pub(super) attrs: Vec<Attribute>,
    pub(super) vis: Visibility,
    pub(super) name: Ident,
    pub(super) patterns: Vec<LitStr>,
    pub(super) flags: Vec<Ident>,
    pub(super) dialect: Option<Ident>,
}

impl Parse for RegexSetInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let attrs = input.call(Attribute::parse_outer)?;
        let vis: Visibility = input.parse()?;
        let name: Ident = input.parse()?;
        input.parse::<Token![,]>()?;
        // The patterns are a bracketed, comma-separated list of string literals.
        let content;
        bracketed!(content in input);
        let patterns: Punctuated<LitStr, Token![,]> =
            content.parse_terminated(syn::parse::ParseBuffer::parse::<LitStr>, Token![,])?;
        // Trailing flags and an optional `dialect = Name`, applied to every pattern.
        let TrailingArgs {
            flags,
            dialect,
            force_backend,
            force_operation,
        } = parse_trailing_args(input)?;
        // A set is one combined automaton over every member, so there is no
        // per-member backend to pin; `RegexSetBuilder` has no counterpart to
        // `RegexBuilder::force_backend` and silently ignoring the request
        // would be worse than refusing it.
        if let Some(ident) = force_backend {
            return Err(syn::Error::new(
                ident.span(),
                "`force_backend` is not available for a regex set",
            ));
        }
        if let Some(ident) = force_operation {
            return Err(syn::Error::new(
                ident.span(),
                "`force_operation` is not available for a regex set",
            ));
        }
        Ok(Self {
            attrs,
            vis,
            name,
            patterns: patterns.into_iter().collect(),
            flags,
            dialect,
        })
    }
}
