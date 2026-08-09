//! Option state shared by the two builders: [`BuilderOptions`].

use crate::compile_error::CompileError;
use crate::dialect::{Dialect, DialectProfile, WordCharacters};
use crate::regex_options::RegexOptions;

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
