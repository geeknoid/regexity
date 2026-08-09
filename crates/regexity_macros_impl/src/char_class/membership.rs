//! Whether a given character is a member of a class or a built-in.
//!
//! The dialect-specific predicates are separate functions rather than a flag,
//! because each is a distinct definition of "word" or "space" rather than a
//! variation on one.
//!
//! Every answer here is the *same* answer the generated matcher will compute,
//! because both sides go through `general_category`, which is one module shared
//! by `#[path]` rather than two copies. That is load-bearing: the compiler
//! reasons about class membership to decide what to emit -- whether two classes
//! are disjoint, whether a SIMD range covers a class -- and an approximation
//! there is not a slower answer but a wrong one.

use super::folding::{ascii_case_variants, case_variants};
use super::{Builtin, ClassItem};

pub(super) fn item_contains(item: &ClassItem, c: char) -> bool {
    match item {
        ClassItem::Range(lo, hi) => *lo <= c && c <= *hi,
        ClassItem::Builtin(b) => builtin_contains(b, c),
    }
}

/// Evaluate a built-in class at compile time using non-ECMAScript (Unicode) semantics.
pub(crate) fn builtin_contains(b: &Builtin, c: char) -> bool {
    match b {
        Builtin::Digit => is_unicode_nd(c),
        Builtin::NotDigit => !builtin_contains(&Builtin::Digit, c),
        Builtin::Word => is_word_char(c),
        Builtin::NotWord => !is_word_char(c),
        Builtin::Space => is_space_char(c),
        Builtin::NotSpace => !is_space_char(c),
        Builtin::AsciiDigit => c.is_ascii_digit(),
        Builtin::AsciiNotDigit => !c.is_ascii_digit(),
        Builtin::AsciiWord => c.is_ascii_alphanumeric() || c == '_',
        Builtin::AsciiNotWord => !(c.is_ascii_alphanumeric() || c == '_'),
        Builtin::PythonWord => is_word_char_python(c),
        Builtin::PythonNotWord => !is_word_char_python(c),
        Builtin::PythonSpace => is_space_python(c),
        Builtin::PythonNotSpace => !is_space_python(c),
        Builtin::DotNetWord => is_word_char_dotnet(c),
        Builtin::DotNetNotWord => !is_word_char_dotnet(c),
        Builtin::AsciiSpace => matches!(c, ' ' | '\t' | '\n' | '\r' | '\u{0B}' | '\u{0C}'),
        Builtin::AsciiNotSpace => !matches!(c, ' ' | '\t' | '\n' | '\r' | '\u{0B}' | '\u{0C}'),
        Builtin::UnicodeCategory(name) => unicode_category_contains(name, c),
        Builtin::NotUnicodeCategory(name) => !unicode_category_contains(name, c),
        Builtin::CategoryMask(mask) => crate::general_category::in_category_mask(*mask, c),
        Builtin::NotCategoryMask(mask) => !crate::general_category::in_category_mask(*mask, c),
        Builtin::CharRanges(ranges) => ranges.iter().any(|(lo, hi)| c >= *lo && c <= *hi),
        Builtin::NotCharRanges(ranges) => !ranges.iter().any(|(lo, hi)| c >= *lo && c <= *hi),
        Builtin::CaseFolded {
            inner,
            ascii,
            negated,
        } => {
            let variants = if *ascii {
                ascii_case_variants(c)
            } else {
                case_variants(c)
            };
            variants.iter().any(|v| builtin_contains(inner, *v)) ^ *negated
        }
    }
}

pub(super) fn is_unicode_nd(c: char) -> bool {
    crate::general_category::is_digit(c)
}

/// `\w` under Unicode-mode shorthand matching, per UTS#18.
pub(super) fn is_word_char(c: char) -> bool {
    crate::general_category::is_word_char(c)
}

/// `\s` under Unicode-mode shorthand matching.
pub(super) fn is_space_char(c: char) -> bool {
    crate::general_category::is_space(c)
}

/// `\w` under Python's `re`, which excludes the join controls UTS#18 includes.
pub(super) fn is_word_char_python(c: char) -> bool {
    crate::general_category::is_word_char_python(c)
}

/// `\w` under .NET, `[\p{L}\p{Mn}\p{Nd}\p{Pc}]`.
pub(super) fn is_word_char_dotnet(c: char) -> bool {
    crate::general_category::is_word_char_dotnet(c)
}

/// `\s` under Python's `re`, which adds the four ASCII information separators.
pub(super) fn is_space_python(c: char) -> bool {
    crate::general_category::is_space_python(c)
}

pub(super) fn unicode_category_contains(name: &str, c: char) -> bool {
    // A boolean property is not a general category and has no mask; it is
    // answered by the `char` method both halves of the compiler agree on.
    if let Some(b) = boolean_property(name, c) {
        return b;
    }
    // Otherwise this is a general category, and the answer is the same one the
    // generated code will compute: the same mask, tested against the same
    // shared table. Scripts, blocks and script extensions never reach here --
    // they are resolved to baked code-point ranges at build time.
    crate::unicode_categories::category_mask(name)
        .is_some_and(|mask| crate::general_category::in_category_mask(mask, c))
}

/// Common boolean Unicode properties, answered by the shared table the runtime
/// uses. Returns `None` for a name that is not one of them.
pub(super) fn boolean_property(name: &str, c: char) -> Option<bool> {
    crate::general_category::boolean_property(name, c)
}

/// The `char` method that answers boolean Unicode property `name`, or `None` if
/// `name` is not one of them.
///
/// This is the single table: [`boolean_property`] evaluates the method it names,
/// and the emitter generates a direct call to it, so the compile-time and emitted
/// answers cannot drift the way two parallel `match`es would. Resolving the name
/// here rather than passing it to the runtime is what keeps `\p{Alphabetic}` from
/// re-matching a string literal once per character tested.
pub(crate) fn boolean_property_method(name: &str) -> Option<&'static str> {
    Some(match name {
        "Alphabetic" | "Alpha" => "is_alphabetic",
        "White_Space" | "WSpace" | "space" => "is_whitespace",
        "Uppercase" | "Upper" => "is_uppercase",
        "Lowercase" | "Lower" => "is_lowercase",
        "ASCII_Hex_Digit" | "AHex" => "is_ascii_hexdigit",
        "Alphanumeric" | "Alnum" => "is_alphanumeric",
        _ => return None,
    })
}
