//! The [`RegexSet`] trait for multi-pattern set matchers.

use crate::{Haystack, SetMatches};

/// A compiled set of regex patterns that can report, in one call, which of its
/// patterns match a haystack. Mirrors the query surface of the `regex` crate's
/// `RegexSet`.
///
/// Like [`Regex`](crate::Regex), generated set types are zero-sized, so the value is just the
/// type's unit value (e.g. `MySet.matches(s)`). Bring the trait into scope with
/// `use regexity::RegexSet`.
///
/// A set reports only *which* patterns match (via [`matches`](RegexSet::matches))
/// or *whether any* matches (via [`is_match`](RegexSet::is_match)); it does not
/// report match positions. Use the individual matchers for that.
///
/// `H` is the haystack kind: `str` for text sets, or `[u8]` for sets compiled
/// with the `bytes` option (see [`bytes::RegexSet`](crate::bytes::RegexSet)).
pub trait RegexSet<H: ?Sized + Haystack = str> {
    /// The number of patterns in the set.
    ///
    /// Fixed when the set is declared, so this is a constant, not a count of
    /// anything matched.
    ///
    /// # Examples
    ///
    /// ```
    /// use regexity::{regex_set, RegexSet};
    ///
    /// regex_set!(Routes, [r"^/api/", r"^/static/", r"^/health$"]);
    ///
    /// assert_eq!(Routes.len(), 3);
    /// assert!(!Routes.is_empty());
    /// ```
    fn len(&self) -> usize;

    /// Whether the set contains no patterns.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Whether any pattern in the set matches anywhere in `haystack`.
    ///
    /// Cheaper than [`matches`](Self::matches) when the identity of the
    /// matching pattern does not matter: it stops at the first hit rather than
    /// evaluating the rest of the set.
    ///
    /// # Examples
    ///
    /// ```
    /// use regexity::{regex_set, RegexSet};
    ///
    /// regex_set!(Routes, [r"^/api/", r"^/static/", r"^/health$"]);
    ///
    /// assert!(Routes.is_match("/api/v1/items"));
    /// assert!(!Routes.is_match("/admin"));
    /// ```
    fn is_match(&self, haystack: impl AsRef<H>) -> bool;

    /// Which patterns in the set match `haystack`, in a single call.
    ///
    /// This is the routing primitive: one pass answers for every pattern at
    /// once, and patterns may overlap, so more than one can match. Indices in
    /// the result are positions in the declared pattern list.
    ///
    /// # Examples
    ///
    /// ```
    /// use regexity::{regex_set, RegexSet};
    ///
    /// regex_set!(Routes, [r"^/api/", r"^/api/v1/", r"^/static/"]);
    ///
    /// let hit = Routes.matches("/api/v1/items");
    /// assert!(hit.matched_any());
    /// assert_eq!(hit.iter().collect::<Vec<_>>(), vec![0, 1]);
    ///
    /// let miss = Routes.matches("/health");
    /// assert!(!miss.matched_any());
    /// ```
    ///
    /// A set reports *which*, never *where*; use the individual matchers for
    /// positions.
    fn matches(&self, haystack: impl AsRef<H>) -> SetMatches;
}
