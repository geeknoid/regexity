//! Option state shared by the two builders: [`BuilderOptions`].

use proc_macro2::{Spacing, TokenStream, TokenTree};

use crate::builder::compile_error::CompileError;
use crate::builder::regex_options::RegexOptions;
use crate::dialect::{Dialect, DialectProfile, WordCharacters};

/// The dialect and flag configuration common to [`RegexBuilder`] and
/// [`RegexSetBuilder`], and the rules for resolving and validating it.
///
/// Both builders offer the same option surface and must answer the same way; a
/// second copy of these rules is a second answer waiting to diverge.
///
/// [`RegexBuilder`]: crate::RegexBuilder
/// [`RegexSetBuilder`]: crate::RegexSetBuilder
#[derive(Clone, Debug)]
pub(crate) struct BuilderOptions {
    /// Flags as set, before dialect implications are applied.
    options: RegexOptions,
    /// Flags the caller set explicitly. A dialect only supplies the flags *not*
    /// in this mask, so `.dialect(..)` and `.unicode(..)` compose regardless of
    /// the order they are called in.
    explicit: RegexOptions,
    dialect: Dialect,
    line_terminator: u8,
}

impl Default for BuilderOptions {
    fn default() -> Self {
        Self {
            options: RegexOptions::NONE,
            explicit: RegexOptions::NONE,
            dialect: Dialect::default(),
            line_terminator: b'\n',
        }
    }
}

impl BuilderOptions {
    /// Set `flag`, and record that the caller asked for it.
    pub(crate) fn set(&mut self, flag: RegexOptions, yes: bool) {
        self.options = if yes {
            self.options | flag
        } else {
            self.options.without(flag)
        };
        self.explicit |= flag;
    }

    pub(crate) fn set_dialect(&mut self, dialect: Dialect) {
        self.dialect = dialect;
    }

    pub(crate) fn set_line_terminator(&mut self, byte: u8) {
        self.line_terminator = byte;
    }

    pub(crate) fn line_terminator(&self) -> u8 {
        self.line_terminator
    }

    /// The resolved dialect profile.
    pub(crate) fn profile(&self) -> DialectProfile {
        self.dialect.profile()
    }

    /// The flags actually in force: the dialect's implications applied wherever
    /// the caller did not set them explicitly.
    pub(crate) fn resolved(&self) -> RegexOptions {
        let profile = self.dialect.profile();
        let mut options = self.options;
        let mut imply = |flag: RegexOptions, yes: bool| {
            if !self.explicit.contains(flag) {
                options = if yes {
                    options | flag
                } else {
                    options.without(flag)
                };
            }
        };
        // An ASCII-word dialect implies `ECMA_SCRIPT`, not `NON_UNICODE`:
        // JavaScript narrows `\w`, `\d`, `\s` and `\b`, but a `\p{…}` written
        // out in full still means the Unicode property, so the blanket
        // "Unicode off" switch would be too strong. `.unicode(true)` is the
        // user-facing override for this, hence the `NON_UNICODE` mask check.
        imply(
            RegexOptions::ECMA_SCRIPT,
            profile.word_characters == WordCharacters::Ascii
                && !self.explicit.contains(RegexOptions::NON_UNICODE),
        );
        // Byte mode forces Unicode off rather than merely implying it: the
        // matcher reads single bytes, so there is no code point for a Unicode
        // class to test. `check` reports the conflict if the caller asked for
        // both.
        if options.contains(RegexOptions::BYTES) {
            options |= RegexOptions::NON_UNICODE;
        }
        options
    }

    /// Reject options the selected dialect does not offer.
    pub(crate) fn check(&self, options: RegexOptions) -> Result<(), CompileError> {
        let profile = self.dialect.profile();
        if self.line_terminator >= 0x80 {
            return Err(CompileError::options(format!(
                "line terminator must be an ASCII byte (< 0x80), got 0x{:02x}",
                self.line_terminator,
            )));
        }
        if options.contains(RegexOptions::BYTES)
            && self.explicit.contains(RegexOptions::NON_UNICODE)
            && !self.options.contains(RegexOptions::NON_UNICODE)
        {
            return Err(CompileError::options(
                "`bytes` and `unicode(true)` conflict: a byte haystack has no code \
                 points, so byte mode always matches with Unicode disabled"
                    .to_string(),
            ));
        }
        if options.contains(RegexOptions::RIGHT_TO_LEFT) && !profile.supports_right_to_left {
            return Err(CompileError::options(format!(
                "right-to-left matching is not part of the {} dialect \
                 (it is a .NET extension; select `Dialect::DotNet` to use it)",
                profile.dialect.name(),
            )));
        }
        Ok(())
    }
}

const RUST_KEYWORDS: &[&str] = &[
    "Self", "abstract", "as", "async", "await", "become", "box", "break", "const", "continue",
    "crate", "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if",
    "impl", "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub",
    "ref", "return", "self", "static", "struct", "super", "trait", "true", "try", "type", "typeof",
    "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
];

/// Validate that `name` is a single non-keyword Rust identifier suitable for
/// a generated matcher type name (and derived identifiers like `{name}Push`).
pub(crate) fn validate_type_name(name: &str) -> Result<(), CompileError> {
    if name.is_empty() || name == "_" || name.starts_with("r#") {
        return Err(CompileError::options(format!(
            "invalid matcher type name {name:?}: expected a non-empty Rust identifier"
        )));
    }
    if RUST_KEYWORDS.contains(&name) {
        return Err(CompileError::options(format!(
            "invalid matcher type name {name:?}: Rust keywords cannot be used as matcher type names"
        )));
    }
    let Ok(stream) = name.parse::<TokenStream>() else {
        return Err(CompileError::options(format!(
            "invalid matcher type name {name:?}: expected a single Rust identifier"
        )));
    };
    let mut tokens = stream.into_iter();
    match (tokens.next(), tokens.next()) {
        (Some(TokenTree::Ident(ident)), None) if ident == name => Ok(()),
        _ => Err(CompileError::options(format!(
            "invalid matcher type name {name:?}: expected a single Rust identifier"
        ))),
    }
}

/// Validate that `path` is a non-empty Rust module path (`[::]ident(::ident)*`)
/// with no arbitrary tokens or injected statements.
pub(crate) fn validate_runtime_path(path: &TokenStream) -> Result<(), CompileError> {
    let tokens: Vec<TokenTree> = path.clone().into_iter().collect();
    if tokens.is_empty() {
        return Err(CompileError::options(
            "invalid runtime_path: path must not be empty".to_string(),
        ));
    }
    let mut index = if matches!(
        tokens.get(0..2),
        Some([TokenTree::Punct(first), TokenTree::Punct(second)])
            if first.as_char() == ':'
                && first.spacing() == Spacing::Joint
                && second.as_char() == ':'
    ) {
        2
    } else {
        0
    };
    let mut saw_segment = false;
    while index < tokens.len() {
        match &tokens[index] {
            TokenTree::Ident(_) => {
                saw_segment = true;
                index += 1;
            }
            _ => {
                return Err(CompileError::options(format!(
                    "invalid runtime_path `{path}`: expected a Rust module path of `::`-separated identifiers"
                )));
            }
        }
        if index < tokens.len() {
            match tokens.get(index..index + 2) {
                Some([TokenTree::Punct(first), TokenTree::Punct(second)])
                    if first.as_char() == ':'
                        && first.spacing() == Spacing::Joint
                        && second.as_char() == ':'
                        && index + 2 < tokens.len() =>
                {
                    index += 2;
                }
                _ => {
                    return Err(CompileError::options(format!(
                        "invalid runtime_path `{path}`: expected `::` between path segments"
                    )));
                }
            }
        }
    }
    if !saw_segment {
        return Err(CompileError::options(format!(
            "invalid runtime_path `{path}`: path must contain at least one identifier segment"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use quote::quote;

    use super::{validate_runtime_path, validate_type_name};
    use crate::CompileErrorKind;

    #[test]
    fn type_name_accepts_valid_identifiers_and_rejects_malformed_ones() {
        validate_type_name("Email").expect("valid ASCII identifier");
        validate_type_name("_Matcher2").expect("valid underscored identifier");

        for bad in [
            "",
            "_",
            "123Bad",
            "Foo Bar",
            "Foo; fn evil()",
            "r#Type",
            "struct",
            "Self",
        ] {
            let err = validate_type_name(bad).unwrap_err();
            assert_eq!(err.kind(), CompileErrorKind::Options, "for {bad:?}");
        }
    }

    #[test]
    fn runtime_path_accepts_module_paths_and_rejects_injected_tokens() {
        validate_runtime_path(&quote! { ::regexity }).expect("valid rooted module path");
        validate_runtime_path(&quote! { crate::rt }).expect("valid crate-relative path");
        validate_runtime_path(&quote! { super::my_crate::re }).expect("valid super-relative path");
        validate_runtime_path(&quote! { regexity }).expect("valid bare path");

        for bad in [
            quote! {},
            quote! { :: },
            quote! { ::regexity:: },
            quote! { ::regexity; fn evil() {} },
            quote! { ::regexity<T> },
            quote! { "regexity" },
        ] {
            let err = validate_runtime_path(&bad).unwrap_err();
            assert_eq!(err.kind(), CompileErrorKind::Options, "for `{bad}`");
        }
    }
}
