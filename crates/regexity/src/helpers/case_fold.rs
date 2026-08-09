//! Unicode simple case-folding orbits for the characters where naive case
//! *mapping* gives the wrong answer.
//!
//! # Why this exists
//!
//! `(?i)` matches characters that are equivalent under Unicode **simple case
//! folding**, which is what the `regex` crate, PCRE and .NET all implement. The
//! obvious approximation — "`c`, plus its single-character `to_uppercase` and
//! `to_lowercase` mappings" — is case *mapping*, and it disagrees with case
//! *folding* in both directions:
//!
//! * It **misses** members. `ß` U+00DF folds together with `ẞ` U+1E9E, but
//!   `to_uppercase('ß')` is the two-character string `"SS"`, so the pair is
//!   lost. Likewise `k` is equivalent to the Kelvin sign `K` U+212A, and `s` to
//!   the long s `ſ` U+017F, neither of which any case mapping produces.
//! * It **invents** members. `ı` U+0131 uppercases to `I`, but U+0131 is
//!   excluded from simple case folding, so `(?i)I` must *not* match it.
//!
//! Because the error runs both ways, an exceptional character's equivalence
//! class has to be **replaced**, not merely extended.
//!
//! # Shared between compile time and runtime, deliberately
//!
//! This file is compiled into two crates: `regexity` (the runtime, for
//! case-insensitive backreference comparison) and `regexity_macros_impl` (the
//! compiler, for expanding `(?i)` character classes). The macro crate pulls it
//! in with a `#[path]` module rather than keeping its own copy, because two
//! copies that drifted apart would mean a pattern folded one way at compile
//! time and compared another way at runtime — silently wrong matches.
//!
//! # Coverage
//!
//! Only the 59 orbits that the naive algorithm gets wrong are stored, covering
//! 147 characters. Every other character is handled by case mapping, which for
//! them agrees with case folding exactly. Regenerate by comparing the naive
//! expansion against simple-case-folding equivalence classes (e.g. ICU's
//! `CaseMapper::simple_fold`) and keeping every class that differs.

static EXCEPTIONAL_ORBITS: &[&[char]] = &[
    &['\u{004B}', '\u{006B}', '\u{212A}'],
    &['\u{0053}', '\u{0073}', '\u{017F}'],
    &['\u{00B5}', '\u{039C}', '\u{03BC}'],
    &['\u{00C5}', '\u{00E5}', '\u{212B}'],
    &['\u{00DF}', '\u{1E9E}'],
    &['\u{0131}'],
    &['\u{01C4}', '\u{01C5}', '\u{01C6}'],
    &['\u{01C7}', '\u{01C8}', '\u{01C9}'],
    &['\u{01CA}', '\u{01CB}', '\u{01CC}'],
    &['\u{01F1}', '\u{01F2}', '\u{01F3}'],
    &['\u{0345}', '\u{0399}', '\u{03B9}', '\u{1FBE}'],
    &['\u{0390}', '\u{1FD3}'],
    &['\u{0392}', '\u{03B2}', '\u{03D0}'],
    &['\u{0395}', '\u{03B5}', '\u{03F5}'],
    &['\u{0398}', '\u{03B8}', '\u{03D1}', '\u{03F4}'],
    &['\u{039A}', '\u{03BA}', '\u{03F0}'],
    &['\u{03A0}', '\u{03C0}', '\u{03D6}'],
    &['\u{03A1}', '\u{03C1}', '\u{03F1}'],
    &['\u{03A3}', '\u{03C2}', '\u{03C3}'],
    &['\u{03A6}', '\u{03C6}', '\u{03D5}'],
    &['\u{03A9}', '\u{03C9}', '\u{2126}'],
    &['\u{03B0}', '\u{1FE3}'],
    &['\u{0412}', '\u{0432}', '\u{1C80}'],
    &['\u{0414}', '\u{0434}', '\u{1C81}'],
    &['\u{041E}', '\u{043E}', '\u{1C82}'],
    &['\u{0421}', '\u{0441}', '\u{1C83}'],
    &['\u{0422}', '\u{0442}', '\u{1C84}', '\u{1C85}'],
    &['\u{042A}', '\u{044A}', '\u{1C86}'],
    &['\u{0462}', '\u{0463}', '\u{1C87}'],
    &['\u{1C88}', '\u{A64A}', '\u{A64B}'],
    &['\u{1E60}', '\u{1E61}', '\u{1E9B}'],
    &['\u{1F80}', '\u{1F88}'],
    &['\u{1F81}', '\u{1F89}'],
    &['\u{1F82}', '\u{1F8A}'],
    &['\u{1F83}', '\u{1F8B}'],
    &['\u{1F84}', '\u{1F8C}'],
    &['\u{1F85}', '\u{1F8D}'],
    &['\u{1F86}', '\u{1F8E}'],
    &['\u{1F87}', '\u{1F8F}'],
    &['\u{1F90}', '\u{1F98}'],
    &['\u{1F91}', '\u{1F99}'],
    &['\u{1F92}', '\u{1F9A}'],
    &['\u{1F93}', '\u{1F9B}'],
    &['\u{1F94}', '\u{1F9C}'],
    &['\u{1F95}', '\u{1F9D}'],
    &['\u{1F96}', '\u{1F9E}'],
    &['\u{1F97}', '\u{1F9F}'],
    &['\u{1FA0}', '\u{1FA8}'],
    &['\u{1FA1}', '\u{1FA9}'],
    &['\u{1FA2}', '\u{1FAA}'],
    &['\u{1FA3}', '\u{1FAB}'],
    &['\u{1FA4}', '\u{1FAC}'],
    &['\u{1FA5}', '\u{1FAD}'],
    &['\u{1FA6}', '\u{1FAE}'],
    &['\u{1FA7}', '\u{1FAF}'],
    &['\u{1FB3}', '\u{1FBC}'],
    &['\u{1FC3}', '\u{1FCC}'],
    &['\u{1FF3}', '\u{1FFC}'],
    &['\u{FB05}', '\u{FB06}'],
];

static ORBIT_INDEX: &[(char, u8)] = &[
    ('\u{004B}', 0),
    ('\u{0053}', 1),
    ('\u{006B}', 0),
    ('\u{0073}', 1),
    ('\u{00B5}', 2),
    ('\u{00C5}', 3),
    ('\u{00DF}', 4),
    ('\u{00E5}', 3),
    ('\u{0131}', 5),
    ('\u{017F}', 1),
    ('\u{01C4}', 6),
    ('\u{01C5}', 6),
    ('\u{01C6}', 6),
    ('\u{01C7}', 7),
    ('\u{01C8}', 7),
    ('\u{01C9}', 7),
    ('\u{01CA}', 8),
    ('\u{01CB}', 8),
    ('\u{01CC}', 8),
    ('\u{01F1}', 9),
    ('\u{01F2}', 9),
    ('\u{01F3}', 9),
    ('\u{0345}', 10),
    ('\u{0390}', 11),
    ('\u{0392}', 12),
    ('\u{0395}', 13),
    ('\u{0398}', 14),
    ('\u{0399}', 10),
    ('\u{039A}', 15),
    ('\u{039C}', 2),
    ('\u{03A0}', 16),
    ('\u{03A1}', 17),
    ('\u{03A3}', 18),
    ('\u{03A6}', 19),
    ('\u{03A9}', 20),
    ('\u{03B0}', 21),
    ('\u{03B2}', 12),
    ('\u{03B5}', 13),
    ('\u{03B8}', 14),
    ('\u{03B9}', 10),
    ('\u{03BA}', 15),
    ('\u{03BC}', 2),
    ('\u{03C0}', 16),
    ('\u{03C1}', 17),
    ('\u{03C2}', 18),
    ('\u{03C3}', 18),
    ('\u{03C6}', 19),
    ('\u{03C9}', 20),
    ('\u{03D0}', 12),
    ('\u{03D1}', 14),
    ('\u{03D5}', 19),
    ('\u{03D6}', 16),
    ('\u{03F0}', 15),
    ('\u{03F1}', 17),
    ('\u{03F4}', 14),
    ('\u{03F5}', 13),
    ('\u{0412}', 22),
    ('\u{0414}', 23),
    ('\u{041E}', 24),
    ('\u{0421}', 25),
    ('\u{0422}', 26),
    ('\u{042A}', 27),
    ('\u{0432}', 22),
    ('\u{0434}', 23),
    ('\u{043E}', 24),
    ('\u{0441}', 25),
    ('\u{0442}', 26),
    ('\u{044A}', 27),
    ('\u{0462}', 28),
    ('\u{0463}', 28),
    ('\u{1C80}', 22),
    ('\u{1C81}', 23),
    ('\u{1C82}', 24),
    ('\u{1C83}', 25),
    ('\u{1C84}', 26),
    ('\u{1C85}', 26),
    ('\u{1C86}', 27),
    ('\u{1C87}', 28),
    ('\u{1C88}', 29),
    ('\u{1E60}', 30),
    ('\u{1E61}', 30),
    ('\u{1E9B}', 30),
    ('\u{1E9E}', 4),
    ('\u{1F80}', 31),
    ('\u{1F81}', 32),
    ('\u{1F82}', 33),
    ('\u{1F83}', 34),
    ('\u{1F84}', 35),
    ('\u{1F85}', 36),
    ('\u{1F86}', 37),
    ('\u{1F87}', 38),
    ('\u{1F88}', 31),
    ('\u{1F89}', 32),
    ('\u{1F8A}', 33),
    ('\u{1F8B}', 34),
    ('\u{1F8C}', 35),
    ('\u{1F8D}', 36),
    ('\u{1F8E}', 37),
    ('\u{1F8F}', 38),
    ('\u{1F90}', 39),
    ('\u{1F91}', 40),
    ('\u{1F92}', 41),
    ('\u{1F93}', 42),
    ('\u{1F94}', 43),
    ('\u{1F95}', 44),
    ('\u{1F96}', 45),
    ('\u{1F97}', 46),
    ('\u{1F98}', 39),
    ('\u{1F99}', 40),
    ('\u{1F9A}', 41),
    ('\u{1F9B}', 42),
    ('\u{1F9C}', 43),
    ('\u{1F9D}', 44),
    ('\u{1F9E}', 45),
    ('\u{1F9F}', 46),
    ('\u{1FA0}', 47),
    ('\u{1FA1}', 48),
    ('\u{1FA2}', 49),
    ('\u{1FA3}', 50),
    ('\u{1FA4}', 51),
    ('\u{1FA5}', 52),
    ('\u{1FA6}', 53),
    ('\u{1FA7}', 54),
    ('\u{1FA8}', 47),
    ('\u{1FA9}', 48),
    ('\u{1FAA}', 49),
    ('\u{1FAB}', 50),
    ('\u{1FAC}', 51),
    ('\u{1FAD}', 52),
    ('\u{1FAE}', 53),
    ('\u{1FAF}', 54),
    ('\u{1FB3}', 55),
    ('\u{1FBC}', 55),
    ('\u{1FBE}', 10),
    ('\u{1FC3}', 56),
    ('\u{1FCC}', 56),
    ('\u{1FD3}', 11),
    ('\u{1FE3}', 21),
    ('\u{1FF3}', 57),
    ('\u{1FFC}', 57),
    ('\u{2126}', 20),
    ('\u{212A}', 0),
    ('\u{212B}', 3),
    ('\u{A64A}', 29),
    ('\u{A64B}', 29),
    ('\u{FB05}', 58),
    ('\u{FB06}', 58),
];

/// The simple-case-folding equivalence class of `c`, if case *mapping* would
/// compute it incorrectly.
///
/// Returns `None` for the overwhelming majority of characters, which means
/// "case mapping is correct here, use it". A returned orbit is complete and
/// sorted, and is the *entire* equivalence class, so callers must use it as-is
/// rather than merging it with anything they derived themselves.
pub(crate) fn exceptional_fold_orbit(c: char) -> Option<&'static [char]> {
    ORBIT_INDEX
        .binary_search_by_key(&c, |&(m, _)| m)
        .ok()
        .map(|i| EXCEPTIONAL_ORBITS[ORBIT_INDEX[i].1 as usize])
}

/// Whether `a` and `b` are case-equivalent, when at least one of them is an
/// exceptional character.
///
/// Orbits partition the exceptional characters, so if only one side is
/// exceptional the two cannot be equivalent.
#[allow(
    dead_code,
    clippy::allow_attributes,
    reason = "this file is shared by the runtime and the compiler; the compiler \
              expands whole orbits and only the runtime compares two characters"
)]
pub(crate) fn exceptional_fold_eq(a: char, b: char) -> Option<bool> {
    match (exceptional_fold_orbit(a), exceptional_fold_orbit(b)) {
        (None, None) => None,
        (Some(o), _) => Some(o.contains(&b)),
        (None, Some(o)) => Some(o.contains(&a)),
    }
}

#[cfg(test)]
mod tests {
    use super::{EXCEPTIONAL_ORBITS, ORBIT_INDEX, exceptional_fold_eq, exceptional_fold_orbit};

    #[test]
    fn index_is_sorted_for_binary_search() {
        for w in ORBIT_INDEX.windows(2) {
            assert!(w[0].0 < w[1].0, "index out of order at {:?}", w[0]);
        }
    }

    #[test]
    fn every_index_entry_points_at_an_orbit_containing_it() {
        for &(c, i) in ORBIT_INDEX {
            let orbit = EXCEPTIONAL_ORBITS[i as usize];
            assert!(
                orbit.contains(&c),
                "U+{:04X} missing from its orbit",
                c as u32
            );
        }
    }

    #[test]
    fn every_orbit_member_is_indexed() {
        for orbit in EXCEPTIONAL_ORBITS {
            for &c in *orbit {
                assert!(
                    exceptional_fold_orbit(c).is_some(),
                    "U+{:04X} not indexed",
                    c as u32
                );
            }
        }
    }

    /// Orbits are equivalence classes, so every member must agree on the class.
    #[test]
    fn orbits_are_closed() {
        for orbit in EXCEPTIONAL_ORBITS {
            for &c in *orbit {
                assert_eq!(exceptional_fold_orbit(c), Some(*orbit));
            }
        }
    }

    #[test]
    fn folding_that_case_mapping_misses() {
        // to_uppercase('ß') is "SS", so mapping never reaches U+1E9E.
        assert_eq!(
            exceptional_fold_orbit('\u{00DF}'),
            Some(&['\u{00DF}', '\u{1E9E}'][..])
        );
        // No case mapping produces the Kelvin sign or the long s.
        assert_eq!(exceptional_fold_eq('k', '\u{212A}'), Some(true));
        assert_eq!(exceptional_fold_eq('s', '\u{017F}'), Some(true));
    }

    #[test]
    fn folding_that_case_mapping_invents() {
        // U+0131 uppercases to 'I' but is excluded from simple case folding.
        assert_eq!(exceptional_fold_orbit('\u{0131}'), Some(&['\u{0131}'][..]));
        assert_eq!(exceptional_fold_eq('\u{0131}', 'I'), Some(false));
        assert_eq!(exceptional_fold_eq('\u{0131}', 'i'), Some(false));
    }

    #[test]
    fn ordinary_characters_are_not_exceptional() {
        for c in ['a', 'Z', '0', '_', ' ', 'é', '\u{4E2D}'] {
            assert_eq!(exceptional_fold_orbit(c), None, "U+{:04X}", c as u32);
        }
        assert_eq!(exceptional_fold_eq('a', 'A'), None);
    }

    #[test]
    fn fold_eq_is_symmetric_across_the_exceptional_boundary() {
        // Orbits partition the exceptional characters, so an exceptional character
        // is never equivalent to an ordinary one — in either argument order.
        assert_eq!(exceptional_fold_eq('\u{00DF}', 'x'), Some(false));
        assert_eq!(exceptional_fold_eq('x', '\u{00DF}'), Some(false));
        // Two members of the same orbit are equivalent from either side.
        assert_eq!(exceptional_fold_eq('\u{00DF}', '\u{1E9E}'), Some(true));
        assert_eq!(exceptional_fold_eq('\u{1E9E}', '\u{00DF}'), Some(true));
        // Neither side exceptional: the caller must decide.
        assert_eq!(exceptional_fold_eq('a', 'A'), None);
    }
}
