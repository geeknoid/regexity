use super::macro_input::MacroInput;
use syn::Token;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
/// Several [`regex!`] declarations, separated by `;`.
pub(super) struct BatchInput {
    pub(super) declarations: Vec<MacroInput>,
}

impl Parse for BatchInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let declarations: Punctuated<MacroInput, Token![;]> =
            input.parse_terminated(MacroInput::parse, Token![;])?;
        Ok(Self {
            declarations: declarations.into_iter().collect(),
        })
    }
}
