use syn::parse::ParseStream;
use syn::{Ident, Token};
/// The trailing arguments shared by `regex!` and `regex_set!`: bare flag
/// identifiers, plus at most one `dialect = Name` and at most one
/// `force_backend = Name`.
pub(super) struct TrailingArgs {
    pub(super) flags: Vec<Ident>,
    pub(super) dialect: Option<Ident>,
    pub(super) force_backend: Option<Ident>,
    pub(super) force_operation: Option<Ident>,
}

/// Parse `, flag, ..., dialect = Name, force_backend = Name` after the pattern.
///
/// Both are key-value rather than bare identifiers because each selects one of
/// several values instead of switching a single thing on, which also keeps
/// their value names out of the flag namespace.
///
/// Stops at a `;` as well as at the end of the input, because that is what
/// separates one [`regexes!`](crate::regexes) declaration from the next; a lone
/// `regex!` never sees one.
pub(super) fn parse_trailing_args(input: ParseStream) -> syn::Result<TrailingArgs> {
    let mut flags = Vec::new();
    let mut dialect: Option<Ident> = None;
    let mut force_backend: Option<Ident> = None;
    let mut force_operation: Option<Ident> = None;
    while input.parse::<Token![,]>().is_ok() {
        if input.is_empty() || input.peek(Token![;]) {
            break; // tolerate a trailing comma
        }
        let ident: Ident = input.parse()?;
        if ident == "dialect" {
            input.parse::<Token![=]>()?;
            let value: Ident = input.parse()?;
            if dialect.is_some() {
                return Err(syn::Error::new(
                    value.span(),
                    "`dialect` given more than once",
                ));
            }
            dialect = Some(value);
        } else if ident == "force_backend" {
            input.parse::<Token![=]>()?;
            let value: Ident = input.parse()?;
            if force_backend.is_some() {
                return Err(syn::Error::new(
                    value.span(),
                    "`force_backend` given more than once",
                ));
            }
            force_backend = Some(value);
        } else if ident == "force_operation" {
            input.parse::<Token![=]>()?;
            let value: Ident = input.parse()?;
            if force_operation.is_some() {
                return Err(syn::Error::new(
                    value.span(),
                    "`force_operation` given more than once",
                ));
            }
            force_operation = Some(value);
        } else {
            flags.push(ident);
        }
    }
    Ok(TrailingArgs {
        flags,
        dialect,
        force_backend,
        force_operation,
    })
}
