use crate::builder::regex_options::RegexOptions;
use crate::dialect::{Dialect, DialectProfile, UnsetBackref, WordCharacters};
/// Fully resolved semantic profile used by every operation selector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SemanticProfile {
    pub(crate) dialect: Dialect,
    pub(crate) dialect_profile: DialectProfile,
    pub(crate) bytes: bool,
    pub(crate) right_to_left: bool,
    pub(crate) unicode_word: bool,
    pub(crate) line_terminator: u8,
    pub(crate) unset_backref: UnsetBackref,
}

impl SemanticProfile {
    pub(crate) fn new(profile: DialectProfile, options: RegexOptions, line_terminator: u8) -> Self {
        Self {
            dialect: profile.dialect,
            dialect_profile: profile,
            bytes: options.contains(RegexOptions::BYTES),
            right_to_left: options.contains(RegexOptions::RIGHT_TO_LEFT),
            unicode_word: !options.contains(RegexOptions::NON_UNICODE)
                && profile.word_characters != WordCharacters::Ascii,
            line_terminator,
            unset_backref: profile.unset_backref,
        }
    }
}
