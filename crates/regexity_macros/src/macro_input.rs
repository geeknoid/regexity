use super::trailing_args::{TrailingArgs, parse_trailing_args};
use syn::parse::{Parse, ParseStream};
use syn::{Attribute, Ident, LitStr, Token, Visibility};
pub(super) struct MacroInput {
    pub(super) attrs: Vec<Attribute>,
    pub(super) vis: Visibility,
    pub(super) name: Ident,
    pub(super) pattern: LitStr,
    pub(super) flags: Vec<Ident>,
    pub(super) dialect: Option<Ident>,
    pub(super) force_backend: Option<Ident>,
    pub(super) force_operation: Option<Ident>,
}

impl Parse for MacroInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let attrs = input.call(Attribute::parse_outer)?;
        let vis: Visibility = input.parse()?;
        let name: Ident = input.parse()?;
        input.parse::<Token![,]>()?;
        let pattern: LitStr = input.parse()?;
        let TrailingArgs {
            flags,
            dialect,
            force_backend,
            force_operation,
        } = parse_trailing_args(input)?;
        Ok(Self {
            attrs,
            vis,
            name,
            pattern,
            flags,
            dialect,
            force_backend,
            force_operation,
        })
    }
}
