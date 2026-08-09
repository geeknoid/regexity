//! [`Haystack`]: the kinds of text a matcher can search.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

use crate::Sink;

/// The text kinds a [`Regex`](crate::Regex) can search: [`str`] and `[u8]`.
///
/// Matchers are `str`-oriented by default. A matcher compiled with the `bytes`
/// option searches `[u8]` instead, so it can be pointed at data that is not valid
/// UTF-8 — the equivalent of the `regex` crate's `regex::bytes::Regex`. Every
/// runtime type ([`Match`](crate::Match), [`Captures`](crate::Captures),
/// [`Split`](crate::Split), …) carries the haystack kind as a type parameter that
/// defaults to `str`, and [`crate::bytes`] aliases the `[u8]` forms.
///
/// Offsets are byte offsets in either mode, so the search machinery itself is
/// shared: this trait only abstracts the few places that need to produce a
/// *borrow of the haystack* rather than a span.
///
/// Its owned form is a [`Sink`] for itself, which is what lets one template
/// expander write into a growing `String`/`Vec<u8>` and into a caller's sink
/// without two copies of the expansion.
///
/// This trait is sealed and cannot be implemented outside this crate.
pub trait Haystack: ToOwned<Owned: Sink<Self>> + sealed::Sealed {
    /// The name [`Match`](crate::Match) gives the matched text when formatting
    /// itself with [`Debug`](core::fmt::Debug).
    #[doc(hidden)]
    const DEBUG_FIELD: &'static str;

    /// Whether positions advance a whole UTF-8 character at a time.
    ///
    /// This decides how a search steps past an empty match: over `str` it must
    /// land on a character boundary, while over `[u8]` every offset is valid and
    /// the step is one byte — which is what `regex::bytes` does.
    #[doc(hidden)]
    const UTF8: bool;

    /// The haystack viewed as bytes.
    fn as_bytes(&self) -> &[u8];

    /// Whether `at` is a position a match may legally begin or end at.
    ///
    /// Every byte offset qualifies over `[u8]`. Over `str` only UTF-8 character
    /// boundaries do, which is what stops a search started mid-character from
    /// producing a span that cannot be sliced. Offsets past the end are reported
    /// as usable so that an out-of-range start is rejected by the search itself,
    /// which already returns `None` for it, rather than panicking.
    #[doc(hidden)]
    fn is_valid_start(&self, at: usize) -> bool;

    /// The `start..end` sub-slice of the haystack.
    ///
    /// # Panics
    ///
    /// Panics if the range is out of bounds, or — for `str` — if either endpoint
    /// is not a UTF-8 character boundary. Spans produced by a matcher always
    /// satisfy both, since a `str` matcher only ever stops on a boundary.
    fn slice(&self, start: usize, end: usize) -> &Self;

    /// An empty owned buffer, to be filled by [`push_to`](Haystack::push_to).
    fn empty_owned() -> Self::Owned;

    /// An empty owned buffer with room for at least `bytes`.
    ///
    /// Replacement output is bounded below by the parts of the haystack that are
    /// *not* replaced, so the input length is a proportionate starting capacity
    /// rather than a guess. This is deliberately unlike the `find_all` case
    /// recorded as "measured and declined" in `DESIGN.md`, whose only available
    /// estimate scales with match count and can reserve megabytes to hold two
    /// matches.
    fn owned_with_capacity(bytes: usize) -> Self::Owned;

    /// Appends this haystack to an owned buffer.
    fn push_to(&self, buf: &mut Self::Owned);

    /// Views bytes known to be a legal haystack as one.
    ///
    /// The push matcher keeps its window in a byte array, because that is the
    /// only buffer whose size can be fixed at compile time, and needs the window
    /// back as an `H` to search it. Only bytes copied out of an `H` at legal
    /// split points ever go in, so this always succeeds.
    ///
    /// # Panics
    ///
    /// Panics if `bytes` is not a legal haystack, which for `str` means not
    /// valid UTF-8.
    #[doc(hidden)]
    fn from_bytes(bytes: &[u8]) -> &Self;

    /// The largest legal split point at or below `at`.
    ///
    /// Every offset qualifies over `[u8]`; over `str` this walks back to a
    /// character boundary, so a retention window computed by arithmetic can be
    /// applied to a `String` buffer without splitting a character.
    #[doc(hidden)]
    fn floor_valid(&self, at: usize) -> usize;

    /// The complete haystack prefix of `bytes`, given that more bytes may
    /// follow, and its byte length.
    ///
    /// A reader hands over whatever arrived, which for `str` may end part-way
    /// through a character. `Some((prefix, n))` says the first `n` bytes are
    /// usable and the rest are the beginning of something; `None` says the
    /// bytes are malformed and no amount of further input will fix them.
    ///
    /// Returning the validated view avoids validating a complete reader block
    /// once to find its prefix and again to turn that prefix into `Self`.
    #[doc(hidden)]
    fn valid_prefix(bytes: &[u8]) -> Option<(&Self, usize)>;
}

impl Haystack for str {
    const DEBUG_FIELD: &'static Self = "string";
    const UTF8: bool = true;

    fn as_bytes(&self) -> &[u8] {
        Self::as_bytes(self)
    }

    fn is_valid_start(&self, at: usize) -> bool {
        at > self.len() || self.is_char_boundary(at)
    }

    fn slice(&self, start: usize, end: usize) -> &Self {
        &self[start..end]
    }

    fn empty_owned() -> Self::Owned {
        String::new()
    }

    fn owned_with_capacity(bytes: usize) -> Self::Owned {
        String::with_capacity(bytes)
    }

    fn push_to(&self, buf: &mut String) {
        buf.push_str(self);
    }

    fn from_bytes(bytes: &[u8]) -> &Self {
        core::str::from_utf8(bytes)
            .expect("window holds bytes copied from `str` at char boundaries")
    }

    fn floor_valid(&self, at: usize) -> usize {
        let mut at = at.min(self.len());
        while at > 0 && !self.is_char_boundary(at) {
            at -= 1;
        }
        at
    }

    fn valid_prefix(bytes: &[u8]) -> Option<(&Self, usize)> {
        match core::str::from_utf8(bytes) {
            Ok(valid) => Some((valid, bytes.len())),
            // `error_len == None` means the input stopped mid-character, which
            // is a truncation the next read may complete. Anything else is
            // malformed and stays malformed.
            Err(e) if e.error_len().is_none() => {
                let valid = e.valid_up_to();
                Some((
                    core::str::from_utf8(&bytes[..valid])
                        .expect("Utf8Error::valid_up_to is a valid UTF-8 prefix"),
                    valid,
                ))
            }
            Err(_) => None,
        }
    }
}

impl Haystack for [u8] {
    const DEBUG_FIELD: &'static str = "bytes";
    const UTF8: bool = false;

    fn as_bytes(&self) -> &[u8] {
        self
    }

    fn is_valid_start(&self, _at: usize) -> bool {
        true
    }

    fn slice(&self, start: usize, end: usize) -> &Self {
        &self[start..end]
    }

    fn empty_owned() -> Vec<u8> {
        Vec::new()
    }

    fn owned_with_capacity(bytes: usize) -> Vec<u8> {
        Vec::with_capacity(bytes)
    }

    fn from_bytes(bytes: &[u8]) -> &Self {
        bytes
    }

    fn floor_valid(&self, at: usize) -> usize {
        at.min(self.len())
    }

    fn push_to(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(self);
    }

    fn valid_prefix(bytes: &[u8]) -> Option<(&Self, usize)> {
        Some((bytes, bytes.len()))
    }
}

#[cfg(test)]
mod tests {
    use super::Haystack;

    #[test]
    fn valid_prefix_returns_the_validated_haystack() {
        assert_eq!(
            <str as Haystack>::valid_prefix("cafe".as_bytes()),
            Some(("cafe", 4))
        );
        assert_eq!(
            <str as Haystack>::valid_prefix(&[b'a', 0xC3]),
            Some(("a", 1))
        );
        assert_eq!(<str as Haystack>::valid_prefix(&[0xFF]), None);
        assert_eq!(
            <[u8] as Haystack>::valid_prefix(&[0xFF]),
            Some((&[0xFF][..], 1))
        );
    }
}

mod sealed {
    pub trait Sealed {}

    impl Sealed for str {}

    impl Sealed for [u8] {}
}
