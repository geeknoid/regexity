//! Input advancement for native one-pass matchers.

/// Advance one byte, or skip UTF-8 continuation bytes in text mode.
#[must_use]
#[inline]
pub fn next_start(haystack: &[u8], at: usize, utf8: bool) -> usize {
    let mut next = at + 1;
    if utf8 {
        while next < haystack.len() && (haystack[next] & 0xC0) == 0x80 {
            next += 1;
        }
    }
    next
}
