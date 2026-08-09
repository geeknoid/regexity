//! Matching over `[u8]` haystacks that need not be valid UTF-8.
//!
//! A matcher compiled with the `bytes` option searches `&[u8]` instead of `&str`,
//! mirroring the `regex` crate's [`regex::bytes`] module. This module holds the
//! `[u8]` forms of the runtime types, so a byte matcher's API reads the same as a
//! text matcher's:
//!
//! ```
//! use regexity::{bytes, regex};
//! use regexity::bytes::Regex as _;
//!
//! regex!(Field, r"[^\x00]+", bytes);
//!
//! // A haystack with a stray 0xFF, which is not valid UTF-8.
//! let m: bytes::Match<'_> = Field.find(b"na\xffme\x00").unwrap();
//! assert_eq!(m.as_bytes(), b"na\xffme");
//! ```
//!
//! These are type aliases, not separate types: every runtime type carries the
//! haystack kind as a parameter that defaults to [`str`] (see [`crate::Haystack`]), so
//! `bytes::Match<'h>` *is* <code>[crate::Match]<'h, [u8]></code>. That means generic code
//! written over [`crate::Haystack`] serves both modes, and the two share one
//! implementation.
//!
//! # How byte mode differs
//!
//! Byte mode is ASCII-oriented, following `regex::bytes` with `(?-u)`:
//!
//! - `.` matches any **byte** except the line terminator (any byte at all under
//!   the `dot_matches_new_line` option), so it can match a single byte in the
//!   middle of a UTF-8 sequence.
//! - `\w`, `\d`, `\s` and `\b` take their ASCII definitions; every byte `>= 0x80`
//!   is a non-word, non-digit, non-space byte.
//! - `(?i)` folds ASCII only.
//! - Unicode character classes (`\p{...}`, and POSIX classes outside ASCII) are
//!   rejected at compile time, because a byte haystack has no code points to test.
//!   Literal non-ASCII characters in the pattern are still fine: they match their
//!   UTF-8 encoding, byte for byte.
//!
//! Spans are byte offsets in both modes, so a byte match may start or end in the
//! middle of a UTF-8 sequence and [`Match::as_bytes`](crate::Match::as_bytes) is
//! the accessor to use — there is no `as_str`.
//!
//! [`regex::bytes`]: https://docs.rs/regex/latest/regex/bytes/index.html

/// A single match in a byte haystack. Alias for <code>[crate::Match]<'h, [u8]></code>.
pub type Match<'h> = crate::Match<'h, [u8]>;

/// Capture-group spans over a byte haystack. Alias for <code>[crate::Captures]<'h, [u8]></code>.
pub type Captures<'h> = crate::Captures<'h, [u8]>;

/// Iterator over non-overlapping matches in a byte haystack. Alias for
/// [`crate::Matches`].
pub type Matches<'r, 'h, R> = crate::Matches<'r, 'h, R, [u8]>;

/// Iterator over the capture groups of each match in a byte haystack. Alias for
/// [`crate::CaptureMatches`].
pub type CaptureMatches<'r, 'h, R> = crate::CaptureMatches<'r, 'h, R, [u8]>;

/// Iterator over the pieces of a byte haystack between matches. Alias for
/// [`crate::Split`].
pub type Split<'r, 'h, R> = crate::Split<'r, 'h, R, [u8]>;

/// Iterator over the groups of a byte [`Captures`]. Alias for
/// [`crate::SubCaptureMatches`].
pub type SubCaptureMatches<'c, 'h> = crate::SubCaptureMatches<'c, 'h, [u8]>;

// The traits are re-exported rather than aliased: a marker trait with a
// blanket impl would name the right bound but would not bring the methods into
// scope, since method resolution looks at the trait that declares them. These
// are the same `Regex`/`RegexSet`/`Replacer` as at the crate root, whose
// haystack parameter the byte matchers instantiate with `[u8]`.
pub use crate::{Regex, RegexSet, Replacer};
