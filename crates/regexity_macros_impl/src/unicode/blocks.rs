//! Build-time resolution of `\p{Is<Block>}` named blocks into code-point ranges.
//!
//! Blocks are, by definition, single contiguous code-point ranges, so a block
//! name resolves to exactly one `(lo, hi)` pair and the generated matcher emits a
//! plain range comparison. This table is small and fixed, so unlike the
//! `regex-syntax`-backed properties in [`crate::unicode::props`] it needs no
//! cargo feature to gate its cost.

/// `(name, first, last)` inclusive code-point ranges for named blocks.
/// Names are matched after the `Is` prefix has been stripped.
static BLOCKS: &[(&str, u32, u32)] = &[
    ("BasicLatin", 0x0000, 0x007F),
    ("Latin-1Supplement", 0x0080, 0x00FF),
    ("LatinExtended-A", 0x0100, 0x017F),
    ("LatinExtended-B", 0x0180, 0x024F),
    ("IPAExtensions", 0x0250, 0x02AF),
    ("SpacingModifierLetters", 0x02B0, 0x02FF),
    ("CombiningDiacriticalMarks", 0x0300, 0x036F),
    ("Greek", 0x0370, 0x03FF),
    ("Cyrillic", 0x0400, 0x04FF),
    ("CyrillicSupplement", 0x0500, 0x052F),
    ("Armenian", 0x0530, 0x058F),
    ("Hebrew", 0x0590, 0x05FF),
    ("Arabic", 0x0600, 0x06FF),
    ("Syriac", 0x0700, 0x074F),
    ("Thaana", 0x0780, 0x07BF),
    ("Devanagari", 0x0900, 0x097F),
    ("Bengali", 0x0980, 0x09FF),
    ("Gurmukhi", 0x0A00, 0x0A7F),
    ("Gujarati", 0x0A80, 0x0AFF),
    ("Oriya", 0x0B00, 0x0B7F),
    ("Tamil", 0x0B80, 0x0BFF),
    ("Telugu", 0x0C00, 0x0C7F),
    ("Kannada", 0x0C80, 0x0CFF),
    ("Malayalam", 0x0D00, 0x0D7F),
    ("Sinhala", 0x0D80, 0x0DFF),
    ("Thai", 0x0E00, 0x0E7F),
    ("Lao", 0x0E80, 0x0EFF),
    ("Tibetan", 0x0F00, 0x0FFF),
    ("Myanmar", 0x1000, 0x109F),
    ("Georgian", 0x10A0, 0x10FF),
    ("HangulJamo", 0x1100, 0x11FF),
    ("Ethiopic", 0x1200, 0x137F),
    ("Cherokee", 0x13A0, 0x13FF),
    ("UnifiedCanadianAboriginalSyllabics", 0x1400, 0x167F),
    ("Ogham", 0x1680, 0x169F),
    ("Runic", 0x16A0, 0x16FF),
    ("Tagalog", 0x1700, 0x171F),
    ("Khmer", 0x1780, 0x17FF),
    ("Mongolian", 0x1800, 0x18AF),
    ("LatinExtendedAdditional", 0x1E00, 0x1EFF),
    ("GreekExtended", 0x1F00, 0x1FFF),
    ("GeneralPunctuation", 0x2000, 0x206F),
    ("SuperscriptsandSubscripts", 0x2070, 0x209F),
    ("CurrencySymbols", 0x20A0, 0x20CF),
    ("CombiningDiacriticalMarksforSymbols", 0x20D0, 0x20FF),
    ("LetterlikeSymbols", 0x2100, 0x214F),
    ("NumberForms", 0x2150, 0x218F),
    ("Arrows", 0x2190, 0x21FF),
    ("MathematicalOperators", 0x2200, 0x22FF),
    ("MiscellaneousTechnical", 0x2300, 0x23FF),
    ("ControlPictures", 0x2400, 0x243F),
    ("OpticalCharacterRecognition", 0x2440, 0x245F),
    ("EnclosedAlphanumerics", 0x2460, 0x24FF),
    ("BoxDrawing", 0x2500, 0x257F),
    ("BlockElements", 0x2580, 0x259F),
    ("GeometricShapes", 0x25A0, 0x25FF),
    ("MiscellaneousSymbols", 0x2600, 0x26FF),
    ("Dingbats", 0x2700, 0x27BF),
    ("BraillePatterns", 0x2800, 0x28FF),
    ("CJKRadicalsSupplement", 0x2E80, 0x2EFF),
    ("KangxiRadicals", 0x2F00, 0x2FDF),
    ("CJKSymbolsandPunctuation", 0x3000, 0x303F),
    ("Hiragana", 0x3040, 0x309F),
    ("Katakana", 0x30A0, 0x30FF),
    ("Bopomofo", 0x3100, 0x312F),
    ("HangulCompatibilityJamo", 0x3130, 0x318F),
    ("Kanbun", 0x3190, 0x319F),
    ("EnclosedCJKLettersandMonths", 0x3200, 0x32FF),
    ("CJKCompatibility", 0x3300, 0x33FF),
    ("CJKUnifiedIdeographsExtensionA", 0x3400, 0x4DBF),
    ("CJKUnifiedIdeographs", 0x4E00, 0x9FFF),
    ("YiSyllables", 0xA000, 0xA48F),
    ("YiRadicals", 0xA490, 0xA4CF),
    ("HangulSyllables", 0xAC00, 0xD7AF),
    ("HighSurrogates", 0xD800, 0xDB7F),
    ("HighPrivateUseSurrogates", 0xDB80, 0xDBFF),
    ("LowSurrogates", 0xDC00, 0xDFFF),
    ("PrivateUse", 0xE000, 0xF8FF),
    ("PrivateUseArea", 0xE000, 0xF8FF),
    ("CJKCompatibilityIdeographs", 0xF900, 0xFAFF),
    ("AlphabeticPresentationForms", 0xFB00, 0xFB4F),
    ("ArabicPresentationForms-A", 0xFB50, 0xFDFF),
    ("CombiningHalfMarks", 0xFE20, 0xFE2F),
    ("CJKCompatibilityForms", 0xFE30, 0xFE4F),
    ("SmallFormVariants", 0xFE50, 0xFE6F),
    ("ArabicPresentationForms-B", 0xFE70, 0xFEFF),
    ("HalfwidthandFullwidthForms", 0xFF00, 0xFFEF),
    ("Specials", 0xFFF0, 0xFFFF),
];

/// Resolve a `\p{Is<Block>}` name to the block's single code-point range.
///
/// `name` still carries its `Is` prefix; a name without one is not a block and
/// yields `None`. Matching is exact, as it was when this resolution happened at
/// match time, and as .NET — whose spelling this is — matches block names.
pub(crate) fn block_ranges(name: &str) -> Option<Vec<(char, char)>> {
    let block = name.strip_prefix("Is")?;
    range_of(|n| n == block)
}

/// Resolve a `\p{In<Block>}` name to the block's single code-point range,
/// matching the block name **loosely**.
///
/// This is Java's spelling, and Java resolves it with
/// `Character.UnicodeBlock.forName`, which accepts the canonical name with
/// spaces, with the spaces removed, or with them replaced by underscores, in
/// any case. So `\p{InCombiningDiacriticalMarks}` and
/// `\p{InSpacing_Modifier_Letters}` are both blocks there, and both appear in
/// real patterns.
pub(crate) fn block_ranges_loose(name: &str) -> Option<Vec<(char, char)>> {
    let block = name.strip_prefix("In")?;
    range_of(|n| normalized_eq(n, block))
}

/// Compare two block names loosely (ASCII case-insensitive, ignoring `_`, `-`,
/// and spaces) without allocating.
fn normalized_eq(left: &str, right: &str) -> bool {
    if left.is_ascii() && right.is_ascii() {
        let l = left
            .bytes()
            .filter(|b| !matches!(b, b'_' | b'-' | b' '))
            .map(|b| b.to_ascii_lowercase());
        let r = right
            .bytes()
            .filter(|b| !matches!(b, b'_' | b'-' | b' '))
            .map(|b| b.to_ascii_lowercase());
        l.eq(r)
    } else {
        let l = left
            .chars()
            .filter(|c| !matches!(c, '_' | '-' | ' '))
            .flat_map(char::to_lowercase);
        let r = right
            .chars()
            .filter(|c| !matches!(c, '_' | '-' | ' '))
            .flat_map(char::to_lowercase);
        l.eq(r)
    }
}

/// The single range of the first block whose name satisfies `matches`.
fn range_of(matches: impl Fn(&str) -> bool) -> Option<Vec<(char, char)>> {
    BLOCKS
        .iter()
        .find(|&&(n, ..)| matches(n))
        .map(|&(_, lo, hi)| {
            vec![(
                char::from_u32(lo).expect("block bounds are scalar values"),
                char::from_u32(hi).expect("block bounds are scalar values"),
            )]
        })
}

#[cfg(test)]
mod tests {
    use super::{block_ranges, block_ranges_loose};

    #[test]
    fn resolves_a_block_to_its_range() {
        assert_eq!(block_ranges("IsBasicLatin"), Some(vec![('\0', '\u{7F}')]));
        assert_eq!(block_ranges("IsGreek"), Some(vec![('\u{370}', '\u{3FF}')]));
        // The last entry, guarding an off-by-one in the table walk.
        assert_eq!(
            block_ranges("IsSpecials"),
            Some(vec![('\u{FFF0}', '\u{FFFF}')])
        );
    }

    #[test]
    fn declines_non_blocks() {
        // No `Is` prefix: a general category, not a block.
        assert_eq!(block_ranges("Lu"), None);
        // `Is` prefix but not a known block name.
        assert_eq!(block_ranges("IsNotABlock"), None);
        // Block names are matched exactly, not loosely.
        assert_eq!(block_ranges("Isbasiclatin"), None);
    }

    /// Java's `\p{In<Block>}` resolves through
    /// `Character.UnicodeBlock.forName`, which is case-insensitive and treats
    /// spaces and underscores as noise.
    #[test]
    fn the_java_in_form_matches_loosely() {
        let marks = Some(vec![('\u{300}', '\u{36F}')]);
        for spelling in [
            "InCombiningDiacriticalMarks",
            "InCombining_Diacritical_Marks",
            "Incombiningdiacriticalmarks",
            "InCombining Diacritical Marks",
        ] {
            assert_eq!(block_ranges_loose(spelling), marks, "{spelling}");
        }
        assert_eq!(
            block_ranges_loose("InSpacing_Modifier_Letters"),
            Some(vec![('\u{2B0}', '\u{2FF}')])
        );
        // Without the `In` prefix, and for a name that is not a block at all.
        assert_eq!(block_ranges_loose("CombiningDiacriticalMarks"), None);
        assert_eq!(block_ranges_loose("InNotABlock"), None);
        // The two prefixes are distinct name spaces and must not cross over.
        assert_eq!(block_ranges_loose("IsBasicLatin"), None);
        assert_eq!(block_ranges("InBasicLatin"), None);
    }
}
