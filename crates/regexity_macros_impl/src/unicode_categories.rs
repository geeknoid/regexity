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

/// Resolve a `\p{Name}` general-category name to its mask, or `None` if the
/// name is not a general category.
///
/// Recognizes the same three spellings the runtime did: a two-letter code
/// (`Lu`), a single-letter group initial (`L`), and a full group name
/// (`Letter`). `LC` is *not* recognized, matching the previous behaviour rather
/// than quietly extending it.
pub(crate) fn category_mask(name: &str) -> Option<u32> {
    let mask = match name {
        "Letter" => initial_mask(b'L'),
        "Mark" => initial_mask(b'M'),
        "Number" => initial_mask(b'N'),
        "Punctuation" => initial_mask(b'P'),
        "Symbol" => initial_mask(b'S'),
        "Separator" => initial_mask(b'Z'),
        "Other" => initial_mask(b'C'),
        _ if name.len() == 2 => code_mask(name),
        // A single letter selects every category sharing that initial.
        _ if name.len() == 1 => initial_mask(name.as_bytes()[0]),
        _ => 0,
    };
    (mask != 0).then_some(mask)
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
    use super::{category_mask, code_mask, initial_mask};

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
        // `LC` was never supported and still is not.
        assert_eq!(category_mask("LC"), None);
        assert_eq!(initial_mask(b'X'), 0);
    }
}
