//! Regex option bitflags.

use core::fmt;
use std::ops::{BitAnd, BitOr, BitOrAssign};

/// Bitflags describing how a pattern is parsed and matched.
///
/// Each flag controls parsing or matching behavior for a compiled pattern.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct RegexOptions(u32);

impl RegexOptions {
    /// No options set.
    pub(crate) const NONE: Self = Self(0);
    /// Case-insensitive matching (`i`).
    // Written as `Self(1)` rather than `Self(1 << 0)`: a zero shift is a no-op, so
    // `<<` vs `>>` there is an unkillable equivalent mutant.
    pub(crate) const IGNORE_CASE: Self = Self(1);
    /// `^` and `$` match at line boundaries (`m`).
    pub(crate) const MULTILINE: Self = Self(1 << 1);
    /// `.` matches any character including `\n` (`s`).
    pub(crate) const SINGLELINE: Self = Self(1 << 2);
    /// Ignore unescaped whitespace and allow `#` comments (`x`).
    pub(crate) const IGNORE_PATTERN_WHITESPACE: Self = Self(1 << 3);
    /// Match from right to left.
    pub(crate) const RIGHT_TO_LEFT: Self = Self(1 << 4);
    /// Use ECMAScript-compliant behavior for `\w`, `\d`, `\s`, and word boundaries.
    pub(crate) const ECMA_SCRIPT: Self = Self(1 << 5);
    /// Treat `\n` as the only line separator (affects `$`/`\Z`).
    pub(crate) const CULTURE_INVARIANT: Self = Self(1 << 6);
    /// Swap the meaning of greedy and lazy quantifiers (`(?U)`).
    pub(crate) const SWAP_GREED: Self = Self(1 << 7);
    /// Treat `\r\n` as a line terminator for `^`/`$`/`.` (CRLF mode).
    pub(crate) const CRLF: Self = Self(1 << 8);
    /// Disable Unicode mode: `\w`/`\d`/`\s`/`\b` use ASCII, `\p{...}` is rejected,
    /// and case-insensitivity is ASCII-only.
    pub(crate) const NON_UNICODE: Self = Self(1 << 9);
    /// Parse `\1`..`\7` octal escapes (`\141` == `a`) when they do not name an
    /// existing capture group.
    pub(crate) const OCTAL: Self = Self(1 << 10);
    /// Match `&[u8]` haystacks rather than `&str`. Implies [`Self::NON_UNICODE`]:
    /// a byte haystack has no code points, so classes are tested per byte.
    pub(crate) const BYTES: Self = Self(1 << 11);
    /// Explicit capture (`n`): a bare `(…)` is non-capturing, so only named
    /// groups take a number. .NET's `RegexOptions.ExplicitCapture`, PCRE's
    /// "no auto capture".
    pub(crate) const EXPLICIT_CAPTURE: Self = Self(1 << 12);

    /// Returns true if all bits in `other` are set in `self`.
    #[inline]
    pub(crate) const fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    /// Returns a copy with the bits in `other` cleared.
    #[inline]
    pub(crate) const fn without(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }
}

impl BitOr for RegexOptions {
    type Output = Self;
    #[inline]
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl BitOrAssign for RegexOptions {
    #[inline]
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl BitAnd for RegexOptions {
    type Output = Self;
    #[inline]
    fn bitand(self, rhs: Self) -> Self {
        Self(self.0 & rhs.0)
    }
}

impl fmt::Debug for RegexOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut parts = Vec::new();
        for (flag, name) in [
            (Self::IGNORE_CASE, "IGNORE_CASE"),
            (Self::MULTILINE, "MULTILINE"),
            (Self::SINGLELINE, "SINGLELINE"),
            (Self::IGNORE_PATTERN_WHITESPACE, "IGNORE_PATTERN_WHITESPACE"),
            (Self::RIGHT_TO_LEFT, "RIGHT_TO_LEFT"),
            (Self::ECMA_SCRIPT, "ECMA_SCRIPT"),
            (Self::CULTURE_INVARIANT, "CULTURE_INVARIANT"),
            (Self::SWAP_GREED, "SWAP_GREED"),
            (Self::CRLF, "CRLF"),
            (Self::NON_UNICODE, "NON_UNICODE"),
            (Self::OCTAL, "OCTAL"),
            (Self::BYTES, "BYTES"),
            (Self::EXPLICIT_CAPTURE, "EXPLICIT_CAPTURE"),
        ] {
            if self.contains(flag) {
                parts.push(name);
            }
        }
        if parts.is_empty() {
            write!(f, "NONE")
        } else {
            write!(f, "{}", parts.join(" | "))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::RegexOptions;

    #[test]
    fn bitor_is_union_not_xor() {
        let a = RegexOptions::IGNORE_CASE;
        let b = RegexOptions::MULTILINE;
        assert!((a | b).contains(a));
        assert!((a | b).contains(b));
        // OR-ing an already-set flag is idempotent.
        assert_eq!(a | a, a);
        assert!((a | a).contains(a));
    }

    #[test]
    fn flags_are_distinct_nonzero_bits() {
        let flags = [
            RegexOptions::IGNORE_CASE,
            RegexOptions::MULTILINE,
            RegexOptions::SINGLELINE,
            RegexOptions::IGNORE_PATTERN_WHITESPACE,
            RegexOptions::RIGHT_TO_LEFT,
            RegexOptions::ECMA_SCRIPT,
            RegexOptions::CULTURE_INVARIANT,
            RegexOptions::SWAP_GREED,
            RegexOptions::CRLF,
            RegexOptions::NON_UNICODE,
            RegexOptions::OCTAL,
            RegexOptions::BYTES,
        ];
        for (i, &f) in flags.iter().enumerate() {
            // Each flag is a non-zero bit not contained in NONE.
            assert!(!RegexOptions::NONE.contains(f));
            for &g in &flags[i + 1..] {
                // Distinct flags do not overlap.
                assert!(!f.contains(g));
                assert!(!g.contains(f));
            }
        }
    }
}
