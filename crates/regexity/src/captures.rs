//! [`Captures`]: the capture-group spans of a successful match.

use core::array::from_fn;
use core::fmt;
use core::ops::Index;

use crate::groups::Groups;
use crate::replacer::expand_template;
use crate::{Haystack, Match, SubCaptureMatches};

/// The set of capture-group spans produced by a successful match, borrowing the
/// haystack it was matched against.
///
/// Group 0 is the overall match. Spans are **byte** offsets into the input. A
/// group that did not participate is `None`.
///
/// `H` is the haystack kind and defaults to [`str`]; a matcher compiled with the
/// `bytes` option produces `Captures<'h, [u8]>`, aliased as
/// [`bytes::Captures`](crate::bytes::Captures).
pub struct Captures<'h, H: ?Sized + Haystack = str> {
    groups: Groups,
    static_captures_len: Option<usize>,
    /// Resolve a group name to its index. The matcher generates this as a `match`
    /// over string literals, which rustc lowers to a switch on length and a
    /// `memcmp` per surviving candidate.
    ///
    /// This replaces the `&'static [(&'static str, usize)]` table `name` used to
    /// walk, which is why it is a pointer rather than a slice: every match builds a
    /// `Captures`, so the eight bytes saved matter more here than the lookup does.
    /// The names themselves remain reachable through
    /// [`Regex::capture_names`](crate::Regex::capture_names).
    lookup: fn(&str) -> Option<usize>,
    text: &'h H,
}

// Written out rather than derived, for the same reason as `Match`: `H` is unsized
// and only borrowed, so a derived `Clone` would wrongly require `H: Clone`.
impl<H: ?Sized + Haystack> Clone for Captures<'_, H> {
    fn clone(&self) -> Self {
        Captures {
            groups: self.groups.clone(),
            static_captures_len: self.static_captures_len,
            lookup: self.lookup,
            text: self.text,
        }
    }
}

impl<H: ?Sized + Haystack + fmt::Debug> fmt::Debug for Captures<'_, H> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Captures")
            .field("groups", &self.groups)
            .field("text", &self.text)
            .finish()
    }
}

impl<'h, H: ?Sized + Haystack> Captures<'h, H> {
    /// Build captures from group spans (group 0 first), its generated
    /// name-to-index resolver, and the borrowed haystack. Intended to be called by the runtime helpers.
    #[cfg(test)]
    pub(crate) fn from_spans(
        ngroups: usize,
        mut spans: impl Iterator<Item = Option<(usize, usize)>>,
        lookup: fn(&str) -> Option<usize>,
        text: &'h H,
    ) -> Self {
        let mut groups = Groups::with_capacity(ngroups);
        if let Some(first) = spans.next() {
            groups.refill(first, spans);
        }
        Captures {
            groups,
            static_captures_len: None,
            lookup,
            text,
        }
    }

    #[inline]
    pub(crate) fn from_cap_slice(
        s: usize,
        e: usize,
        caps: &[Option<(usize, usize)>],
        ngroups: usize,
        lookup: fn(&str) -> Option<usize>,
        text: &'h H,
    ) -> Self {
        Captures {
            groups: Groups::from_cap_slice(Some((s, e)), caps, ngroups),
            static_captures_len: None,
            lookup,
            text,
        }
    }

    /// Attach the participating capture count computed by the generated matcher.
    #[doc(hidden)]
    #[must_use]
    pub fn with_static_captures_len(mut self, len: Option<usize>) -> Self {
        self.static_captures_len = len;
        self
    }

    /// The overall match (group 0).
    #[must_use]
    pub fn overall(&self) -> Match<'h, H> {
        self.get(0)
            .expect("group 0 is always set on a successful match")
    }

    /// The span of capture group `i`, if it participated.
    ///
    /// Group 0 is the overall match. A group that did not take part in the
    /// match yields `None`, which is distinct from a group that matched empty.
    ///
    /// # Examples
    ///
    /// ```
    /// use regexity::{regex, Regex};
    ///
    /// regex!(Pair, r"(\d+)(?:-(\d+))?");
    ///
    /// let caps = Pair.captures("10-20").unwrap();
    /// assert_eq!(caps.get(0).unwrap().as_str(), "10-20");
    /// assert_eq!(caps.get(1).unwrap().as_str(), "10");
    /// assert_eq!(caps.get(2).unwrap().as_str(), "20");
    ///
    /// // The optional group never ran, so it is absent rather than empty.
    /// let caps = Pair.captures("10").unwrap();
    /// assert!(caps.get(2).is_none());
    /// assert!(caps.get(9).is_none());
    /// ```
    #[must_use]
    pub fn get(&self, i: usize) -> Option<Match<'h, H>> {
        let (s, e) = self.groups.get(i)?;
        Some(Match::new(self.text, s, e))
    }

    /// The span of the named capture group, if it exists and participated.
    ///
    /// An unknown name yields `None` rather than panicking, so a typo is a
    /// silent miss — prefer [`get`](Self::get) with a checked index where the
    /// group is required.
    ///
    /// # Examples
    ///
    /// ```
    /// use regexity::{regex, Regex};
    ///
    /// regex!(Date, r"(?<y>\d{4})-(?<m>\d{2})");
    ///
    /// let caps = Date.captures("2024-06").unwrap();
    /// assert_eq!(caps.name("y").unwrap().as_str(), "2024");
    /// assert_eq!(caps.name("m").unwrap().range(), 5..7);
    /// assert!(caps.name("nope").is_none());
    /// ```
    #[must_use]
    pub fn name(&self, name: &str) -> Option<Match<'h, H>> {
        self.get((self.lookup)(name)?)
    }

    /// The matched text of capture group `i`, if it participated.
    #[must_use]
    pub fn text(&self, i: usize) -> Option<&'h H> {
        self.get(i).map(|m| m.as_haystack())
    }

    /// The matched text of a named capture group, if it exists and participated.
    #[must_use]
    pub fn name_text(&self, name: &str) -> Option<&'h H> {
        self.name(name).map(|m| m.as_haystack())
    }

    /// Number of capture-group slots (including group 0).
    ///
    /// This counts the slots the pattern declares, not the groups that
    /// participated, so it is the same for every match of a given pattern.
    ///
    /// # Examples
    ///
    /// ```
    /// use regexity::{regex, Regex};
    ///
    /// regex!(Pair, r"(\d+)(?:-(\d+))?");
    ///
    /// // Two groups plus the overall match, even when group 2 did not run.
    /// assert_eq!(Pair.captures("10").unwrap().len(), 3);
    /// assert_eq!(Pair.captures("10-20").unwrap().len(), 3);
    /// ```
    #[must_use]
    pub fn len(&self) -> usize {
        self.groups.len()
    }

    /// Whether there are no group slots (never true for a successful match).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.groups.len() == 0
    }

    /// An iterator over every capture group's [`Match`] in index order, yielding
    /// `None` for groups that did not participate. The first item is the overall
    /// match (always `Some`). Mirrors `regex::Captures::iter`.
    #[must_use]
    pub fn iter(&self) -> SubCaptureMatches<'_, 'h, H> {
        SubCaptureMatches { caps: self, i: 0 }
    }

    /// Expands the `$`-template against these captures, appending to `dst`.
    /// Recognizes `$N`, `$name`, `${N}`, `${name}`, `$0` (whole match) and `$$`
    /// (a literal `$`). Mirrors `regex::Captures::expand`, letting callers reuse
    /// a buffer.
    ///
    /// An unbraced reference takes the longest run of `[0-9A-Za-z_]`, so `$1a`
    /// is the name `1a`, not group 1 followed by `a`; brace it as `${1}a` to
    /// stop the name early. Unknown groups expand to nothing, and a `$` with no
    /// name after it stays literal.
    pub fn expand(&self, template: &H, dst: &mut H::Owned) {
        expand_template(template, self, dst);
    }

    /// Returns the overall match text plus the text of the `N` participating
    /// capture groups in index order, for ergonomic destructuring.
    /// Mirrors `regex::Captures::extract`.
    ///
    /// # Panics
    ///
    /// Panics if the number of participating capture groups can vary between
    /// matches, or if `N` is not the fixed number of participating explicit
    /// groups (`Regex::static_captures_len() - 1`).
    #[must_use]
    pub fn extract<const N: usize>(&self) -> (&'h H, [&'h H; N]) {
        let explicit = self
            .static_captures_len
            .expect("Captures::extract: pattern does not have a static capture count")
            .checked_sub(1)
            .expect("Captures::extract: static capture count must include group 0");
        assert_eq!(
            explicit, N,
            "Captures::extract: pattern has {explicit} participating explicit groups, but {N} were requested",
        );
        let full = self
            .text(0)
            .expect("group 0 is always set on a successful match");
        let mut participating = self.iter().skip(1).flatten();
        let groups: [&'h H; N] = from_fn(|_| {
            participating
                .next()
                .expect("Captures::extract: a requested capture group did not participate")
                .as_haystack()
        });
        (full, groups)
    }
}

impl<'c, 'h, H: ?Sized + Haystack> IntoIterator for &'c Captures<'h, H> {
    type Item = Option<Match<'h, H>>;
    type IntoIter = SubCaptureMatches<'c, 'h, H>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<H: ?Sized + Haystack> Index<usize> for Captures<'_, H> {
    type Output = H;

    /// The matched text of capture group `i`.
    ///
    /// # Panics
    ///
    /// Panics if `i` is out of range or the group did not participate.
    fn index(&self, index: usize) -> &H {
        self.text(index)
            .unwrap_or_else(|| panic!("no group at index {index}, or it did not participate"))
    }
}

impl<'n, H: ?Sized + Haystack> Index<&'n str> for Captures<'_, H> {
    type Output = H;

    /// The matched text of the named capture group `name`.
    ///
    /// # Panics
    ///
    /// Panics if no group is named `name`, or the group did not participate.
    fn index(&self, index: &'n str) -> &H {
        self.name_text(index)
            .unwrap_or_else(|| panic!("no group named '{index}', or it did not participate"))
    }
}

// Direct unit test for empty-detection: the differential corpus can't reach it,
// since a matched `Captures` always has at least one group.
#[cfg(test)]
mod tests {
    use super::Captures;
    use core::iter::{empty, once};

    #[test]
    fn captures_is_empty_reflects_group_count() {
        // A zero-group `Captures` is empty; any group makes it non-empty.
        let empty = Captures::from_spans(0, empty(), |_| None, "");
        assert!(empty.is_empty());
        assert_eq!(empty.len(), 0);
        let one = Captures::from_spans(1, once(Some((0, 1))), |_| None, "ab");
        assert!(!one.is_empty());
        assert_eq!(one.len(), 1);
    }
}
