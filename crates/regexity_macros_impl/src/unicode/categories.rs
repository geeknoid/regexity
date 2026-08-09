//! Build-time resolution of `\p{...}` general categories into a bitmask.
//!
//! A general category cannot be baked into code-point ranges the way a block or
//! a script can: `Lu` alone is 651 disjoint ranges and `L` is 677, so inlining
//! them would trade a table lookup for an unbounded pile of comparisons. What
//! *can* be resolved at build time is the **name**, which is a compile-time
//! constant that the generated matcher was otherwise re-parsing for every
//! character tested.
//!
//! So a name resolves here to a 30-bit mask, one bit per category, which the
//! runtime tests with a single shift and AND against the category of the
//! character in hand.
//!
//! The bit assignment is regexity's own, deliberately not the discriminant of
//! the upstream `GeneralCategory` enum: that enum is ordered alphabetically, so
//! a new Unicode category added upstream would renumber the existing ones and
//! silently change what every previously generated mask means. The runtime
//! `category_bit` mirrors this list and the two must stay in step.

use std::cell::RefCell;
use std::rc::Rc;

use crate::bounded_cache::BoundedCache;

type MaskRangesCache = BoundedCache<u32, Rc<[(char, char)]>>;

thread_local! {
    static MASK_RANGES: RefCell<MaskRangesCache> =
        RefCell::new(BoundedCache::default());
}

/// The mask bit for a two-letter general-category code, or 0 for a name that is
/// not one.
fn code_mask(code: &str) -> u32 {
    match code {
        "Lu" => 1 << 0,
        "Ll" => 1 << 1,
        "Lt" => 1 << 2,
        "Lm" => 1 << 3,
        "Lo" => 1 << 4,
        "Mn" => 1 << 5,
        "Mc" => 1 << 6,
        "Me" => 1 << 7,
        "Nd" => 1 << 8,
        "Nl" => 1 << 9,
        "No" => 1 << 10,
        "Pc" => 1 << 11,
        "Pd" => 1 << 12,
        "Ps" => 1 << 13,
        "Pe" => 1 << 14,
        "Pi" => 1 << 15,
        "Pf" => 1 << 16,
        "Po" => 1 << 17,
        "Sm" => 1 << 18,
        "Sc" => 1 << 19,
        "Sk" => 1 << 20,
        "So" => 1 << 21,
        "Zs" => 1 << 22,
        "Zl" => 1 << 23,
        "Zp" => 1 << 24,
        "Cc" => 1 << 25,
        "Cf" => 1 << 26,
        "Cs" => 1 << 27,
        "Co" => 1 << 28,
        "Cn" => 1 << 29,
        _ => 0,
    }
}

/// The union of every category whose two-letter code starts with `initial`.
fn initial_mask(initial: u8) -> u32 {
    const CODES: &[&str] = &[
        "Lu", "Ll", "Lt", "Lm", "Lo", "Mn", "Mc", "Me", "Nd", "Nl", "No", "Pc", "Pd", "Ps", "Pe",
        "Pi", "Pf", "Po", "Sm", "Sc", "Sk", "So", "Zs", "Zl", "Zp", "Cc", "Cf", "Cs", "Co", "Cn",
    ];
    CODES
        .iter()
        .filter(|c| c.as_bytes()[0] == initial)
        .map(|c| code_mask(c))
        .fold(0, |a, b| a | b)
}

/// The UCD long value alias of every general category, plus the `LC` group and
/// the abbreviated aliases `cntrl`, `digit` and `punct`, matched loosely.
///
/// These are the spellings `PropertyValueAliases.txt` gives, and they are what
/// a pattern written for the `regex` crate uses: `regex::Regex::new` accepts
/// `\p{Uppercase_Letter}`, `\p{Space_Separator}`, `\p{Nonspacing_Mark}`,
/// `\p{Punct}` and `\p{Cntrl}`, all of which are aliases resolved from this
/// table and none of which the short-code path above can answer.
///
/// The lookup is loose in the UCD sense — case-insensitive, ignoring `_`, `-`
/// and spaces — because that is how every engine that accepts these names
/// matches them; the two-letter codes and group initials stay exact so that
/// `\p{Qq}` remains the error it has always been.
fn alias_code(normalized: &str) -> Option<&'static str> {
    Some(match normalized {
        "uppercaseletter" => "Lu",
        "lowercaseletter" => "Ll",
        "titlecaseletter" => "Lt",
        "modifierletter" => "Lm",
        "otherletter" => "Lo",
        "nonspacingmark" => "Mn",
        "spacingmark" | "combiningspacingmark" => "Mc",
        "enclosingmark" => "Me",
        "decimalnumber" | "digit" => "Nd",
        "letternumber" => "Nl",
        "othernumber" => "No",
        "connectorpunctuation" => "Pc",
        "dashpunctuation" => "Pd",
        "openpunctuation" => "Ps",
        "closepunctuation" => "Pe",
        "initialpunctuation" => "Pi",
        "finalpunctuation" => "Pf",
        "otherpunctuation" => "Po",
        "mathsymbol" => "Sm",
        "currencysymbol" => "Sc",
        "modifiersymbol" => "Sk",
        "othersymbol" => "So",
        "spaceseparator" => "Zs",
        "lineseparator" => "Zl",
        "paragraphseparator" => "Zp",
        "control" | "cntrl" => "Cc",
        "format" => "Cf",
        "surrogate" => "Cs",
        "privateuse" => "Co",
        "unassigned" => "Cn",
        _ => return None,
    })
}

/// The group a UCD long alias names, for the seven single-letter groups plus
/// `LC`. Separate from [`alias_code`] because a group is a *union* of codes
/// rather than one code.
fn alias_group_mask(normalized: &str) -> u32 {
    match normalized {
        "letter" => initial_mask(b'L'),
        "casedletter" | "lc" => code_mask("Lu") | code_mask("Ll") | code_mask("Lt"),
        "mark" | "combiningmark" => initial_mask(b'M'),
        "number" => initial_mask(b'N'),
        "punctuation" | "punct" => initial_mask(b'P'),
        "symbol" => initial_mask(b'S'),
        "separator" => initial_mask(b'Z'),
        "other" => initial_mask(b'C'),
        _ => 0,
    }
}

/// Loosely normalize an ASCII UCD property value name into `buf`: lowercase,
/// dropping `_`, `-`, and spaces.
fn normalize_ascii<'a>(name: &str, buf: &'a mut [u8; 64]) -> Option<&'a str> {
    let mut len = 0;
    for b in name.bytes() {
        if matches!(b, b'_' | b'-' | b' ') {
            continue;
        }
        if !b.is_ascii() || len == buf.len() {
            return None;
        }
        buf[len] = b.to_ascii_lowercase();
        len += 1;
    }
    core::str::from_utf8(&buf[..len]).ok()
}

/// Resolve a `\p{Name}` general-category name to its mask, or `None` if the
/// name is not a general category.
///
/// Recognizes a two-letter code (`Lu`), a single-letter group initial (`L`),
/// and — loosely, as the UCD matches property values — the long value aliases
/// and group names (`Uppercase_Letter`, `Letter`, `Cased_Letter`/`LC`).
pub(crate) fn category_mask(name: &str) -> Option<u32> {
    let mask = match name {
        // `LC` is the one two-letter spelling that is a *group* rather than a
        // category code, so the short-code path cannot answer it.
        "LC" | "lc" => alias_group_mask("lc"),
        _ if name.len() == 2 => code_mask(name),
        // A single letter selects every category sharing that initial.
        _ if name.len() == 1 => initial_mask(name.as_bytes()[0]),
        _ => {
            let mut buf = [0u8; 64];
            let normalized = normalize_ascii(name, &mut buf)?;
            match alias_code(normalized) {
                Some(code) => code_mask(code),
                None => alias_group_mask(normalized),
            }
        }
    };
    (mask != 0).then_some(mask)
}

/// The scalar values whose general category is in `mask`, as merged inclusive
/// ranges.
///
/// The table is the same one the DFA lowering reads, sorted and disjoint, so
/// selecting the runs whose bit is in `mask` and gluing the adjacent survivors
/// back together is the whole computation.
pub(crate) fn mask_ranges(mask: u32) -> Rc<[(char, char)]> {
    if let Some(ranges) = MASK_RANGES.with(|cache| cache.borrow().get(&mask).cloned()) {
        return ranges;
    }
    let ranges: Rc<[(char, char)]> = Rc::from(resolve_mask_ranges(mask));
    MASK_RANGES.with(|cache| {
        cache.borrow_mut().insert(mask, Rc::clone(&ranges));
    });
    ranges
}

fn resolve_mask_ranges(mask: u32) -> Vec<(char, char)> {
    static RUNS: &[(char, char, u32)] = include!("../dfa/category_ranges.rs");
    let mut out: Vec<(char, char)> = Vec::new();
    for &(lo, hi, bit) in RUNS {
        if mask & bit == 0 {
            continue;
        }
        match out.last_mut() {
            // Adjacent runs of the same selected categories are one range. The
            // surrogate gap is not a break: no scalar value lives there, so
            // `char_after` steps straight over it.
            Some(last) if char_after(last.1) == Some(lo) => last.1 = hi,
            _ => out.push((lo, hi)),
        }
    }
    out
}

/// The next scalar value after `c`, stepping over the surrogate gap. `None` at
/// `char::MAX`.
fn char_after(c: char) -> Option<char> {
    let next = u32::from(c) + 1;
    if next == 0xD800 {
        return char::from_u32(0xE000);
    }
    char::from_u32(next)
}

/// Whether `\p{name}` has an exact build-time membership test.
///
/// True for every genuine general category, which `general_category` settles
/// outright from the same table the runtime uses. False for the names that fall
/// through to the boolean properties, which are `char`-predicate answers that
/// both sides agree on but that are not general categories.
pub(crate) fn category_membership_exact(name: &str) -> bool {
    category_mask(name).is_some()
}

#[cfg(test)]
mod tests {
    use super::{category_mask, code_mask, initial_mask, mask_ranges, resolve_mask_ranges};

    #[test]
    fn cached_masks_preserve_ranges_and_owned_results() {
        for mask in [0, 1, 1 << 29, u32::MAX, (1 << 0) | (1 << 29)] {
            let expected = resolve_mask_ranges(mask);
            let first = mask_ranges(mask);
            let second = mask_ranges(mask);
            assert_eq!(&*first, expected.as_slice());
            assert!(std::rc::Rc::ptr_eq(&first, &second));
        }
    }

    #[test]
    fn resolves_two_letter_codes() {
        assert_eq!(category_mask("Lu"), Some(1));
        assert_eq!(category_mask("Ll"), Some(1 << 1));
        // The last code in the list, guarding an off-by-one in the assignment.
        assert_eq!(category_mask("Cn"), Some(1 << 29));
    }

    #[test]
    fn a_group_is_the_union_of_its_members() {
        let letter = category_mask("Letter").unwrap();
        assert_eq!(category_mask("L"), Some(letter));
        for code in ["Lu", "Ll", "Lt", "Lm", "Lo"] {
            assert_eq!(letter & code_mask(code), code_mask(code), "{code}");
        }
        assert_eq!(letter & code_mask("Nd"), 0);
        // `Other` includes the unassigned category, as the runtime test did.
        assert_ne!(category_mask("C").unwrap() & code_mask("Cn"), 0);
    }

    #[test]
    fn declines_non_categories() {
        assert_eq!(category_mask("Greek"), None);
        assert_eq!(category_mask("Alphabetic"), None);
        // A single letter naming no category.
        assert_eq!(category_mask("X"), None);
        // Two letters naming no category.
        assert_eq!(category_mask("Qq"), None);
        // A near-miss on a long alias.
        assert_eq!(category_mask("Uppercase_Letters"), None);
        assert_eq!(initial_mask(b'X'), 0);
    }

    /// The UCD long value aliases, which are what a pattern written for the
    /// `regex` crate uses. Each must name exactly the code it is an alias for.
    #[test]
    fn resolves_ucd_long_aliases() {
        for (alias, code) in [
            ("Uppercase_Letter", "Lu"),
            ("Lowercase_Letter", "Ll"),
            ("Titlecase_Letter", "Lt"),
            ("Nonspacing_Mark", "Mn"),
            ("Spacing_Mark", "Mc"),
            ("Enclosing_Mark", "Me"),
            ("Decimal_Number", "Nd"),
            ("Letter_Number", "Nl"),
            ("Other_Number", "No"),
            ("Connector_Punctuation", "Pc"),
            ("Dash_Punctuation", "Pd"),
            ("Open_Punctuation", "Ps"),
            ("Close_Punctuation", "Pe"),
            ("Initial_Punctuation", "Pi"),
            ("Final_Punctuation", "Pf"),
            ("Other_Punctuation", "Po"),
            ("Math_Symbol", "Sm"),
            ("Currency_Symbol", "Sc"),
            ("Modifier_Symbol", "Sk"),
            ("Other_Symbol", "So"),
            ("Space_Separator", "Zs"),
            ("Line_Separator", "Zl"),
            ("Paragraph_Separator", "Zp"),
            ("Control", "Cc"),
            ("cntrl", "Cc"),
            ("Format", "Cf"),
            ("Surrogate", "Cs"),
            ("Private_Use", "Co"),
            ("Unassigned", "Cn"),
            ("Modifier_Letter", "Lm"),
            ("Other_Letter", "Lo"),
        ] {
            assert_eq!(category_mask(alias), Some(code_mask(code)), "{alias}");
        }
    }

    /// UCD value matching is loose: case, `_`, `-` and spaces are ignored.
    #[test]
    fn long_aliases_are_matched_loosely() {
        let lu = code_mask("Lu");
        for spelling in [
            "Uppercase_Letter",
            "uppercase_letter",
            "UppercaseLetter",
            "Uppercase-Letter",
            "Uppercase Letter",
        ] {
            assert_eq!(category_mask(spelling), Some(lu), "{spelling}");
        }
    }

    /// `Punct` is the `P` group and `LC` the three cased letter categories,
    /// both of which the short-code path cannot answer.
    #[test]
    fn resolves_group_aliases() {
        assert_eq!(category_mask("Punct"), category_mask("P"));
        assert_eq!(category_mask("punct"), category_mask("P"));
        assert_eq!(category_mask("Combining_Mark"), category_mask("M"));
        let cased = category_mask("LC").expect("LC is the cased-letter group");
        assert_eq!(cased, category_mask("Cased_Letter").unwrap());
        assert_eq!(
            cased,
            code_mask("Lu") | code_mask("Ll") | code_mask("Lt"),
            "LC is exactly Lu, Ll and Lt"
        );
        // ...and nothing else: `Lm` and `Lo` are letters but not cased ones.
        assert_eq!(cased & code_mask("Lm"), 0);
    }
}
