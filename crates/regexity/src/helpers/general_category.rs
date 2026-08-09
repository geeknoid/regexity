//! The Unicode general category of a character, and the bitmask the compiler
//! and the runtime agree to encode a `\p{...}` category set in.
//!
//! Shared verbatim between the code generator and the runtime rather than
//! copied. The compiler resolves a category *name* to a mask and reasons about
//! class membership with it; the generated code tests that same mask against
//! the category of the character in hand. Two copies that drifted would not
//! fail to build -- they would quietly disagree about what a class contains,
//! and the compiler would optimise on one answer while the matcher returned the
//! other.
//!
//! The bit assignment is regexity's own, deliberately not the discriminant of
//! the upstream `GeneralCategory` enum: that enum is ordered alphabetically, so
//! a category added in a future Unicode release would renumber the existing
//! variants and silently change the meaning of every mask already baked into
//! generated code. `regexity_macros_impl::unicode_categories` maps *names* onto
//! this same list, and `unicode_categories::tests` checks the two agree.
#![allow(
    unreachable_pub,
    dead_code,
    clippy::allow_attributes,
    reason = "shared by #[path] with the code generator, which uses a different subset than the runtime does"
)]

use core::cmp::Ordering;

use unicode_general_category::{GeneralCategory, get_general_category};

/// The two-letter abbreviation for a Unicode general category.
pub fn category_code(g: GeneralCategory) -> &'static str {
    use GeneralCategory::{
        ClosePunctuation, ConnectorPunctuation, Control, CurrencySymbol, DashPunctuation,
        DecimalNumber, EnclosingMark, FinalPunctuation, Format, InitialPunctuation, LetterNumber,
        LineSeparator, LowercaseLetter, MathSymbol, ModifierLetter, ModifierSymbol, NonspacingMark,
        OpenPunctuation, OtherLetter, OtherNumber, OtherPunctuation, OtherSymbol,
        ParagraphSeparator, PrivateUse, SpaceSeparator, SpacingMark, Surrogate, TitlecaseLetter,
        UppercaseLetter,
    };
    match g {
        UppercaseLetter => "Lu",
        LowercaseLetter => "Ll",
        TitlecaseLetter => "Lt",
        ModifierLetter => "Lm",
        OtherLetter => "Lo",
        NonspacingMark => "Mn",
        SpacingMark => "Mc",
        EnclosingMark => "Me",
        DecimalNumber => "Nd",
        LetterNumber => "Nl",
        OtherNumber => "No",
        ConnectorPunctuation => "Pc",
        DashPunctuation => "Pd",
        OpenPunctuation => "Ps",
        ClosePunctuation => "Pe",
        InitialPunctuation => "Pi",
        FinalPunctuation => "Pf",
        OtherPunctuation => "Po",
        MathSymbol => "Sm",
        CurrencySymbol => "Sc",
        ModifierSymbol => "Sk",
        OtherSymbol => "So",
        SpaceSeparator => "Zs",
        LineSeparator => "Zl",
        ParagraphSeparator => "Zp",
        Control => "Cc",
        Format => "Cf",
        Surrogate => "Cs",
        PrivateUse => "Co",
        // `GeneralCategory` is `#[non_exhaustive]`, so a catch-all is mandatory;
        // folding `Unassigned` into it keeps the arm reachable.
        _ => "Cn",
    }
}

/// The mask bit regexity assigns to a general category.
///
/// Deliberately not the upstream discriminant: `GeneralCategory` is ordered
/// alphabetically, so a category added in a future Unicode release would
/// renumber the existing variants and silently change the meaning of every mask
/// already baked into generated code. This list is regexity's own and mirrors
/// `regexity_macros_impl::unicode_categories`.
pub fn category_bit(g: GeneralCategory) -> u32 {
    use GeneralCategory::{
        ClosePunctuation, ConnectorPunctuation, Control, CurrencySymbol, DashPunctuation,
        DecimalNumber, EnclosingMark, FinalPunctuation, Format, InitialPunctuation, LetterNumber,
        LineSeparator, LowercaseLetter, MathSymbol, ModifierLetter, ModifierSymbol, NonspacingMark,
        OpenPunctuation, OtherLetter, OtherNumber, OtherPunctuation, OtherSymbol,
        ParagraphSeparator, PrivateUse, SpaceSeparator, SpacingMark, Surrogate, TitlecaseLetter,
        UppercaseLetter,
    };
    match g {
        UppercaseLetter => 0,
        LowercaseLetter => 1,
        TitlecaseLetter => 2,
        ModifierLetter => 3,
        OtherLetter => 4,
        NonspacingMark => 5,
        SpacingMark => 6,
        EnclosingMark => 7,
        DecimalNumber => 8,
        LetterNumber => 9,
        OtherNumber => 10,
        ConnectorPunctuation => 11,
        DashPunctuation => 12,
        OpenPunctuation => 13,
        ClosePunctuation => 14,
        InitialPunctuation => 15,
        FinalPunctuation => 16,
        OtherPunctuation => 17,
        MathSymbol => 18,
        CurrencySymbol => 19,
        ModifierSymbol => 20,
        OtherSymbol => 21,
        SpaceSeparator => 22,
        LineSeparator => 23,
        ParagraphSeparator => 24,
        Control => 25,
        Format => 26,
        Surrogate => 27,
        PrivateUse => 28,
        // `Cn`. Also the catch-all a `#[non_exhaustive]`-style upstream addition
        // would land in, which is the conservative answer: an unrecognized
        // category is unassigned as far as any baked mask is concerned.
        _ => 29,
    }
}

/// Membership test for a `\p{...}` general category, given the category mask
/// the code generator resolved the property name to.
///
/// This replaces passing the property name in as a runtime `&str` and
/// re-parsing it per character.
#[inline]
#[must_use]
pub fn in_category_mask(mask: u32, c: char) -> bool {
    // `\p{L}` over Cyrillic text is a common scanner path. This block is almost
    // entirely letters; spelling its two letter runs avoids two dependent table
    // loads for every character while retaining exact general-category
    // semantics around the intervening symbol and combining marks.
    if mask == 0x1F && ('\u{0400}'..='\u{052F}').contains(&c) {
        return c <= '\u{0481}' || c >= '\u{048A}';
    }
    // ASCII fast path for the common letter/digit categories, skipping the
    // general-category table lookup entirely.
    let g = match c {
        'A'..='Z' => GeneralCategory::UppercaseLetter,
        'a'..='z' => GeneralCategory::LowercaseLetter,
        '0'..='9' => GeneralCategory::DecimalNumber,
        _ => get_general_category(c),
    };
    mask & (1 << category_bit(g)) != 0
}

/// `\d` — Unicode decimal digit (general category Nd).
#[inline]
#[must_use]
pub fn is_digit(c: char) -> bool {
    if c.is_ascii() {
        return c.is_ascii_digit();
    }
    get_general_category(c) == GeneralCategory::DecimalNumber
}

/// Code points that are UTS#18 word characters but that the runtime's
/// general-category tables do not identify as such.
///
/// UTS#18 defines `\w` as
/// `[\p{Alphabetic} \p{M} \p{Nd} \p{Pc} \p{Join_Control}]`. Every component is
/// a general category except `Alphabetic`, which is *derived*:
/// `L*` + `Nl` + `Other_Alphabetic`. `Other_Alphabetic` is mostly marks, which
/// `\p{M}` already covers, so the residual is small — chiefly enclosed and
/// squared Latin letters such as `ⓐ` U+24D0 and `🄾` U+1F13E.
///
/// `Join_Control` (U+200C/U+200D) is listed here as well, so that `\w` and `\b`
/// agree on what a word character is.
///
/// To regenerate: for every code point, keep those where
/// `Alphabetic ∪ Join_Control` holds but the general-category test in
/// [`is_word_char`] does not, then coalesce into ranges. Some entries also
/// absorb version skew between that reference data and the runtime's
/// `unicode-general-category` tables; that is intentional, since the newer
/// answer is the correct one.
pub static EXTRA_WORD_RANGES: &[(u32, u32)] = &[
    (0x088F, 0x088F),
    (0x0C5C, 0x0C5C),
    (0x0CDC, 0x0CDC),
    (0x200C, 0x200D),
    (0x24B6, 0x24E9),
    (0xA7CE, 0xA7CF),
    (0xA7D2, 0xA7D2),
    (0xA7D4, 0xA7D4),
    (0xA7F1, 0xA7F1),
    (0x1_0940, 0x1_0959),
    (0x1_0EC5, 0x1_0EC7),
    (0x1_0EFA, 0x1_0EFB),
    (0x1_1B60, 0x1_1B67),
    (0x1_1DB0, 0x1_1DDB),
    (0x1_6EA0, 0x1_6EB8),
    (0x1_6EBB, 0x1_6ED3),
    (0x1_6FF2, 0x1_6FF6),
    (0x1_87F8, 0x1_87FF),
    (0x1_8D09, 0x1_8D1E),
    (0x1_8D80, 0x1_8DF2),
    (0x1_E6C0, 0x1_E6DE),
    (0x1_E6E0, 0x1_E6F5),
    (0x1_E6FE, 0x1_E6FF),
    (0x1_F130, 0x1_F149),
    (0x1_F150, 0x1_F169),
    (0x1_F170, 0x1_F189),
    (0x2_B73A, 0x2_B73F),
    (0x2_CEA2, 0x2_CEAD),
    (0x3_23B0, 0x3_3479),
];

/// `\w` — word character, per UTS#18:
/// `[\p{Alphabetic} \p{M} \p{Nd} \p{Pc} \p{Join_Control}]`.
#[inline]
#[must_use]
pub fn is_word_char(c: char) -> bool {
    use GeneralCategory::{
        ConnectorPunctuation, DecimalNumber, EnclosingMark, LetterNumber, LowercaseLetter,
        ModifierLetter, NonspacingMark, OtherLetter, SpacingMark, TitlecaseLetter, UppercaseLetter,
    };
    // ASCII [A-Za-z0-9_] avoids a Unicode general-category lookup.
    if c.is_ascii() {
        return c.is_ascii_alphanumeric() || c == '_';
    }
    if matches!(
        get_general_category(c),
        // \p{L*}
        UppercaseLetter
            | LowercaseLetter
            | TitlecaseLetter
            | ModifierLetter
            | OtherLetter
            // Nl: the other general-category component of \p{Alphabetic}
            | LetterNumber
            // \p{M} in full: Mn, Mc, Me
            | NonspacingMark
            | SpacingMark
            | EnclosingMark
            // \p{Nd} and \p{Pc}
            | DecimalNumber
            | ConnectorPunctuation
    ) {
        return true;
    }

    let cp = c as u32;
    EXTRA_WORD_RANGES
        .binary_search_by(|&(lo, hi)| {
            if cp < lo {
                Ordering::Greater
            } else if cp > hi {
                Ordering::Less
            } else {
                Ordering::Equal
            }
        })
        .is_ok()
}

/// `\s` — whitespace: ASCII whitespace controls, NEL, and category Z*.
#[inline]
#[must_use]
pub fn is_space(c: char) -> bool {
    use GeneralCategory::{LineSeparator, ParagraphSeparator, SpaceSeparator};
    // ASCII whitespace is limited to these controls plus space.
    if c.is_ascii() {
        return matches!(c, '\t' | '\n' | '\u{0B}' | '\u{0C}' | '\r' | ' ');
    }
    c == '\u{85}'
        || matches!(
            get_general_category(c),
            SpaceSeparator | LineSeparator | ParagraphSeparator
        )
}

/// `\w` under Python's `re`, which is not the UTS#18 set.
///
/// `CPython` defines `\w` as `str.isalnum() or c == '_'`. Classifying every
/// scalar value with `python3` gives exactly `L*`, `Nd`, `Nl`, `No` and `_`:
/// unlike the Rust `regex` crate it excludes combining marks, connector
/// punctuation other than `_`, and the join controls, and unlike it includes
/// `No`.
#[inline]
#[must_use]
pub fn is_word_char_python(c: char) -> bool {
    use GeneralCategory::{
        DecimalNumber, LetterNumber, LowercaseLetter, ModifierLetter, OtherLetter, OtherNumber,
        TitlecaseLetter, UppercaseLetter,
    };
    if c.is_ascii() {
        return c.is_ascii_alphanumeric() || c == '_';
    }
    matches!(
        get_general_category(c),
        UppercaseLetter
            | LowercaseLetter
            | TitlecaseLetter
            | ModifierLetter
            | OtherLetter
            | DecimalNumber
            | LetterNumber
            | OtherNumber
    )
}

/// `\w` under .NET, which is documented as `[\p{L}\p{Mn}\p{Nd}\p{Pc}]`.
///
/// Classifying every scalar value with `Regex.IsMatch(s, @"^\w$")` on .NET 8
/// confirms exactly that set: unlike UTS#18 it excludes `Mc`, `Me`, `Nl` and the
/// join controls, and unlike [`is_word_char_python`] it includes `Mn` and all of
/// `Pc` but excludes `Nl` and `No`.
///
/// The sweep also shows no astral code point matches, because a .NET `Regex`
/// runs over UTF-16 code units and a supplementary character is two lone
/// surrogates. `regexity` matches over scalar values, so it applies the category
/// test uniformly instead.
#[inline]
#[must_use]
pub fn is_word_char_dotnet(c: char) -> bool {
    use GeneralCategory::{
        ConnectorPunctuation, DecimalNumber, LowercaseLetter, ModifierLetter, NonspacingMark,
        OtherLetter, TitlecaseLetter, UppercaseLetter,
    };
    if c.is_ascii() {
        return c.is_ascii_alphanumeric() || c == '_';
    }
    matches!(
        get_general_category(c),
        UppercaseLetter
            | LowercaseLetter
            | TitlecaseLetter
            | ModifierLetter
            | OtherLetter
            | NonspacingMark
            | DecimalNumber
            | ConnectorPunctuation
    )
}

/// `\s` under Python's `re`.
///
/// `CPython` adds the four ASCII information separators `\x1c`–`\x1f`, which are
/// not `White_Space` and so are not matched by [`is_space`].
#[inline]
#[must_use]
pub fn is_space_python(c: char) -> bool {
    matches!(c, '\u{1C}'..='\u{1F}') || is_space(c)
}

/// Membership test for a `\p{Name}` class.
///
/// Common boolean Unicode properties backed by `std`/`core` `char` predicates.
/// Returns `None` for names that are not a recognized boolean property. Must stay
/// in sync with the compile-time `char_class::boolean_property`.
pub fn boolean_property(name: &str, c: char) -> Option<bool> {
    Some(match name {
        "Alphabetic" | "Alpha" => c.is_alphabetic(),
        "White_Space" | "WSpace" | "space" => c.is_whitespace(),
        "Uppercase" | "Upper" => c.is_uppercase(),
        "Lowercase" | "Lower" => c.is_lowercase(),
        "ASCII_Hex_Digit" | "AHex" => c.is_ascii_hexdigit(),
        "Alphanumeric" | "Alnum" => c.is_alphanumeric(),
        _ => return None,
    })
}

/// The category-code initial letter for a full general-category group name.
pub fn group_initial(name: &str) -> Option<u8> {
    Some(match name {
        "Letter" => b'L',
        "Mark" => b'M',
        "Number" => b'N',
        "Punctuation" => b'P',
        "Symbol" => b'S',
        "Separator" => b'Z',
        "Other" => b'C',
        _ => return None,
    })
}

/// Membership test for a `\p{...}` general category, given by name.
///
/// Recognizes one- or two-letter codes (`Lu`, `L`) and full group names
/// (`Letter`). Every other `\p{...}` form — blocks, scripts, script
/// extensions, boolean properties, `age=` — is resolved to baked code-point
/// ranges at build time and never reaches this function.
#[inline]
#[must_use]
pub fn in_unicode_category(name: &str, c: char) -> bool {
    if let Some(b) = boolean_property(name, c) {
        return b;
    }
    // ASCII fast path for the common letter/digit categories: compute the 2-letter
    // category code directly, skipping the Unicode general-category table lookup.
    let code = match c {
        'A'..='Z' => "Lu",
        'a'..='z' => "Ll",
        '0'..='9' => "Nd",
        _ => category_code(get_general_category(c)),
    };
    match name.len() {
        1 => code.as_bytes()[0] == name.as_bytes()[0],
        2 => code == name,
        // A full category-group name (`Letter`, `Number`, …). Scripts and script
        // extensions are resolved to baked ranges at build time, never here.
        _ => group_initial(name).is_some_and(|g| code.as_bytes()[0] == g),
    }
}
