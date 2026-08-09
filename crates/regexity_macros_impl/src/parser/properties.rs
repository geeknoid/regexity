//! The `\p{...}` name spaces that are not the shared UCD core.
//!
//! Every dialect understands the general categories, the scripts and the
//! boolean properties under their UCD spellings, and that part is resolved by
//! [`crate::unicode_categories`] and [`crate::unicode_props`]. What is *not*
//! shared is the extra name space each engine layers on top, and two engines
//! give the same spelling different sets: `\p{Punct}` is the Unicode `P`
//! category in the `regex` crate and in Perl but the ASCII punctuation set in
//! Java, and `\p{Cntrl}` is `Cc` (which reaches U+009F) in the first two and
//! `[\x00-\x1F\x7F]` in Java.
//!
//! So the dialect's own name space is consulted **first**, and only a name it
//! does not claim falls through to the shared UCD resolution. That ordering is
//! the whole point: it is what stops a Java pattern from silently acquiring
//! Perl's much larger `\p{Punct}`.
//!
//! Java's sets are the ones its `Pattern` javadoc spells out character by
//! character; Perl's were measured on a live `perl` one code point at a time
//! (`\p{Blank}` matches U+2003 and U+00A0, `\p{XDigit}` matches U+FF10,
//! `\p{Punct}` matches U+2013), which is how they were confirmed to be the
//! *Unicode* versions of the POSIX sets rather than the ASCII ones.

use crate::char_class::Builtin;
use crate::dialect::PropertyNames;
use crate::unicode_categories::{category_mask, mask_ranges};

use super::class::posix_to_builtin;

/// Resolve `\p{name}` (or `\P{name}` when `negated`) in the dialect's own name
/// space, or `None` when the name belongs to the shared UCD core.
pub(super) fn dialect_property(names: PropertyNames, name: &str, negated: bool) -> Option<Builtin> {
    match names {
        PropertyNames::Ucd | PropertyNames::DotNet => None,
        PropertyNames::Perl => perl_property(name, negated),
        PropertyNames::Java => java_property(name, negated),
    }
}

/// Perl's POSIX-flavoured property names, which name the **Unicode** version of
/// each set.
///
/// Only the names whose Unicode reading this crate can state exactly are here.
/// `\p{Graph}` and `\p{Print}` are deliberately absent: Perl defines them by
/// subtraction from `\p{Any}`, which is thousands of ranges, and guessing at
/// them would be the silent wrong answer the dialect feature exists to prevent.
/// The rest of Perl's POSIX names (`Alpha`, `Alnum`, `Lower`, `Upper`, `Space`,
/// `Digit`, `Punct`, `Cntrl`, `ASCII`) are already the shared UCD reading, so
/// they need no entry.
fn perl_property(name: &str, negated: bool) -> Option<Builtin> {
    let flip = |b: Builtin, complement: Builtin| if negated { complement } else { b };
    Some(match name {
        // `\p{Word}` is `\w`: measured, U+03B1 and `_` both match.
        "Word" | "XPosixWord" | "PerlWord" => flip(Builtin::Word, Builtin::NotWord),
        // `\p{XDigit}` is `Hex_Digit`, not `[0-9A-Fa-f]`: U+FF10 matches.
        "XDigit" | "XPosixXDigit" => return hex_digit(negated),
        // `\p{Blank}` is horizontal whitespace: a tab or a space separator.
        // U+00A0 matches (it is `Zs`) and U+2003 matches.
        "Blank" | "XPosixBlank" => {
            let mut ranges = vec![('\t', '\t')];
            ranges.extend(mask_ranges(category_mask("Zs")?));
            ranges.sort_unstable();
            flip(
                Builtin::CharRanges(ranges.clone()),
                Builtin::NotCharRanges(ranges),
            )
        }
        _ => return None,
    })
}

/// `Hex_Digit`, resolved through the shared property tables so that the answer
/// is the one Unicode version this build was compiled against.
fn hex_digit(negated: bool) -> Option<Builtin> {
    let ranges = crate::unicode_props::property_to_ranges("Hex_Digit")?;
    Some(if negated {
        Builtin::NotCharRanges(ranges)
    } else {
        Builtin::CharRanges(ranges)
    })
}

/// Java's name space: the thirteen US-ASCII POSIX classes, `\p{L1}` and
/// `\p{all}`, `\p{In<Block>}`, `\p{Is<UcdName>}`, and `\p{java<Predicate>}`.
fn java_property(name: &str, negated: bool) -> Option<Builtin> {
    // The POSIX classes are US-ASCII in Java, exactly as its javadoc spells
    // them out, and exactly what `[[:name:]]` already means here. They shadow
    // the identically spelled UCD aliases, which is the collision this whole
    // module exists for.
    if let Some(posix) = java_posix_name(name) {
        return posix_to_builtin(posix, negated);
    }
    if let Some(b) = java_character_predicate(name, negated) {
        return Some(b);
    }
    // Java's `Is` prefix names a script, a binary property or a general
    // category -- never a block, which it spells `In`. .NET reads the same
    // prefix as a block, so the two readings cannot share one resolution order
    // and Java's is settled here.
    if let Some(stripped) = name.strip_prefix("Is")
        && let Some(b) = ucd_name(stripped, negated)
    {
        return Some(b);
    }
    let ranges = match name {
        // `Pattern` defines `\p{L1}` as Latin-1 and `\p{all}` as everything.
        "L1" => vec![('\0', '\u{FF}')],
        "all" => vec![('\0', char::MAX)],
        _ => crate::unicode_blocks::block_ranges_loose(name)?,
    };
    Some(ranges_builtin(ranges, negated))
}

/// A script, boolean property or general category under its UCD spelling.
fn ucd_name(name: &str, negated: bool) -> Option<Builtin> {
    if let Some(ranges) = crate::unicode_props::property_to_ranges(name) {
        return Some(ranges_builtin(ranges, negated));
    }
    let mask = category_mask(name)?;
    Some(if negated {
        Builtin::NotCategoryMask(mask)
    } else {
        Builtin::CategoryMask(mask)
    })
}

/// The POSIX bracket-class name a Java `\p{...}` POSIX spelling stands for.
///
/// Java's names are capitalized (`XDigit`) and the bracket classes are lower
/// case (`xdigit`), so this is the translation between the two rather than a
/// second copy of the sets.
fn java_posix_name(name: &str) -> Option<&'static str> {
    Some(match name {
        "Lower" => "lower",
        "Upper" => "upper",
        "ASCII" => "ascii",
        "Alpha" => "alpha",
        "Digit" => "digit",
        "Alnum" => "alnum",
        "Punct" => "punct",
        "Graph" => "graph",
        "Print" => "print",
        "Blank" => "blank",
        "Cntrl" => "cntrl",
        "XDigit" => "xdigit",
        "Space" => "space",
        _ => return None,
    })
}

/// `\p{java<Predicate>}`, which Java documents as "equivalent to
/// `java.lang.Character.is<Predicate>()`".
///
/// Each is stated as the general categories or the Unicode property the
/// `Character` method is specified in terms of, rather than as a table of code
/// points, so the answers move with the Unicode version this build carries.
fn java_character_predicate(name: &str, negated: bool) -> Option<Builtin> {
    let code = |c: &str| category_mask(c).expect("a two-letter general-category code");
    let mask = match name {
        // isLowerCase / isUpperCase are `Ll`/`Lu` plus Other_Lowercase /
        // Other_Uppercase, which is exactly the Unicode `Lowercase` and
        // `Uppercase` properties.
        "javaLowerCase" => return named_property("Lowercase", negated),
        "javaUpperCase" => return named_property("Uppercase", negated),
        "javaAlphabetic" => return named_property("Alphabetic", negated),
        "javaIdeographic" => return named_property("Ideographic", negated),
        "javaMirrored" => return named_property("Bidi_Mirrored", negated),
        "javaWhitespace" => return Some(ranges_builtin(java_whitespace_ranges(), negated)),
        // isISOControl is stated as a range pair, not a category.
        "javaISOControl" => {
            return Some(ranges_builtin(
                vec![('\0', '\u{1F}'), ('\u{7F}', '\u{9F}')],
                negated,
            ));
        }
        "javaIdentifierIgnorable" => {
            let mut ranges = IGNORABLE_CONTROLS.to_vec();
            ranges.extend(mask_ranges(code("Cf")));
            ranges.sort_unstable();
            return Some(ranges_builtin(ranges, negated));
        }
        "javaTitleCase" => code("Lt"),
        "javaDigit" => code("Nd"),
        "javaLetter" => code("L"),
        "javaSpaceChar" => code("Z"),
        "javaLetterOrDigit" => code("L") | code("Nd"),
        "javaUnicodeIdentifierStart" => code("L") | code("Nl"),
        "javaJavaIdentifierStart" => code("L") | code("Nl") | code("Sc") | code("Pc"),
        // The two `...Part` predicates also admit every ignorable character,
        // which is `Cf` plus a handful of control ranges -- categories and bare
        // ranges together, so they cannot be one mask.
        "javaUnicodeIdentifierPart" => {
            let categories =
                code("L") | code("Nl") | code("Nd") | code("Mn") | code("Mc") | code("Pc");
            return Some(java_identifier_part(categories | code("Cf"), negated));
        }
        "javaJavaIdentifierPart" => {
            let categories = code("L")
                | code("Nl")
                | code("Nd")
                | code("Mn")
                | code("Mc")
                | code("Pc")
                | code("Sc");
            return Some(java_identifier_part(categories | code("Cf"), negated));
        }
        // isDefined is "assigned a meaning in Unicode", i.e. anything but `Cn`.
        "javaDefined" => !code("Cn") & ALL_CATEGORIES,
        _ => return None,
    };
    Some(if negated {
        Builtin::NotCategoryMask(mask)
    } else {
        Builtin::CategoryMask(mask)
    })
}

/// The identifier-part predicates are a union of categories *and* the ignorable
/// controls, so they cannot be one mask; they are assembled from both.
///
/// Kept out of [`java_character_predicate`]'s mask table for that reason.
fn java_identifier_part(start_mask: u32, negated: bool) -> Builtin {
    let mut ranges = mask_ranges(start_mask);
    ranges.extend_from_slice(IGNORABLE_CONTROLS);
    ranges.sort_unstable();
    ranges_builtin(ranges, negated)
}

/// The control characters `Character.isIdentifierIgnorable` accepts, alongside
/// the `Cf` format characters.
const IGNORABLE_CONTROLS: &[(char, char)] =
    &[('\0', '\u{8}'), ('\u{E}', '\u{1B}'), ('\u{7F}', '\u{9F}')];

/// Every general-category bit, so that "not `Cn`" is a mask rather than a
/// complement the emitter would have to take at match time.
const ALL_CATEGORIES: u32 = (1 << 30) - 1;

/// `Character.isWhitespace`: a Unicode space separator that is *not* one of the
/// three non-breaking ones, or one of the ASCII layout controls.
///
/// The exclusion list is the javadoc's, and it is why this cannot be the `Z`
/// mask: U+00A0 is `Zs` but is not Java whitespace.
fn java_whitespace_ranges() -> Vec<(char, char)> {
    let separators = category_mask("Z").expect("Z is a general-category group");
    let mut chars: Vec<char> = mask_ranges(separators)
        .into_iter()
        .flat_map(|(lo, hi)| lo..=hi)
        .filter(|c| !matches!(c, '\u{A0}' | '\u{2007}' | '\u{202F}'))
        .collect();
    chars.extend('\t'..='\r');
    chars.extend('\u{1C}'..='\u{1F}');
    chars.sort_unstable();
    let mut ranges: Vec<(char, char)> = Vec::new();
    for c in chars {
        match ranges.last_mut() {
            Some(last) if u32::from(last.1) + 1 == u32::from(c) => last.1 = c,
            _ => ranges.push((c, c)),
        }
    }
    ranges
}

fn ranges_builtin(ranges: Vec<(char, char)>, negated: bool) -> Builtin {
    if negated {
        Builtin::NotCharRanges(ranges)
    } else {
        Builtin::CharRanges(ranges)
    }
}

/// A boolean Unicode property by name, through the shared build-time tables.
/// `None` when the name's category feature is switched off, which the caller
/// turns into the usual "requires the `unicode-bool` feature" diagnostic.
fn named_property(name: &str, negated: bool) -> Option<Builtin> {
    let ranges = crate::unicode_props::property_to_ranges(name)?;
    Some(ranges_builtin(ranges, negated))
}
