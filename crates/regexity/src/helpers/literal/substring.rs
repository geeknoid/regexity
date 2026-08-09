//! Fixed-needle substring search: [`Substring`].

/// Reusable SIMD substring searcher for a fixed needle. Build the
/// `memmem::Finder` once per pattern via `OnceLock` to avoid per-call setup.
#[derive(Debug)]
pub struct Substring {
    finder: memchr::memmem::Finder<'static>,
    single: Option<u8>,
}

impl Substring {
    /// Build a searcher for a `'static` needle, borrowing it.
    ///
    /// This is what generated code calls: every emitted needle is a byte-string
    /// literal, so it already has the `'static` lifetime the finder wants and
    /// nothing needs to be copied.
    #[must_use]
    pub fn new(needle: &'static [u8]) -> Self {
        Self {
            finder: memchr::memmem::Finder::new(needle),
            single: match needle {
                [byte] => Some(*byte),
                _ => None,
            },
        }
    }

    /// Find the needle at or after byte offset `from`.
    #[inline]
    #[must_use]
    pub fn find(&self, bytes: &[u8], from: usize) -> Option<usize> {
        if from > bytes.len() {
            return None;
        }
        let haystack = &bytes[from..];
        self.single
            .map_or_else(
                || self.finder.find(haystack),
                |byte| memchr::memchr(byte, haystack),
            )
            .map(|i| i + from)
    }

    /// Count non-overlapping occurrences of a non-empty needle.
    #[inline]
    #[must_use]
    pub fn count(&self, bytes: &[u8], needle_len: usize) -> usize {
        debug_assert!(needle_len > 0);
        if let Some(byte) = self.single {
            return memchr::memchr_iter(byte, bytes).count();
        }
        let mut count = 0;
        let mut from = 0;
        while let Some(start) = self.finder.find(&bytes[from..]) {
            count += 1;
            from += start + needle_len;
        }
        count
    }
}

/// Find the next stop byte from `from`, or `bytes.len()` if none, using SIMD for
/// 1–3 stop bytes.
///
/// `from` past the end of `bytes` yields `bytes.len()` (no stop byte can follow),
/// matching the bounds tolerance of the other scanners in this module.
#[inline]
#[must_use]
pub fn scan_to(bytes: &[u8], from: usize, stops: &[u8]) -> usize {
    if from >= bytes.len() {
        return bytes.len();
    }
    let hay = &bytes[from..];
    let found = match stops {
        [a] => memchr::memchr(*a, hay),
        [a, b] => memchr::memchr2(*a, *b, hay),
        [a, b, c] => memchr::memchr3(*a, *b, *c, hay),
        _ => hay.iter().position(|x| stops.contains(x)),
    };
    found.map_or(bytes.len(), |i| from + i)
}

/// Whether `byte` occurs in `bytes` at or after `from`.
#[inline(always)]
#[must_use]
pub fn contains_byte(bytes: &[u8], from: usize, byte: u8) -> bool {
    memchr::memchr(byte, &bytes[from.min(bytes.len())..]).is_some()
}

/// Find the last candidate byte in `floor..before`, using SIMD for 1-3 bytes.
///
/// Both bounds are clamped to the haystack. The returned position is absolute.
#[inline]
#[must_use]
pub fn scan_back_to(bytes: &[u8], floor: usize, before: usize, candidates: &[u8]) -> Option<usize> {
    let before = before.min(bytes.len());
    let floor = floor.min(before);
    let hay = &bytes[floor..before];
    let found = match candidates {
        [a] => memchr::memrchr(*a, hay),
        [a, b] => memchr::memrchr2(*a, *b, hay),
        [a, b, c] => memchr::memrchr3(*a, *b, *c, hay),
        _ => hay.iter().rposition(|x| candidates.contains(x)),
    };
    found.map(|i| floor + i)
}

#[cfg(test)]
mod tests {
    use super::{Substring, contains_byte, scan_back_to, scan_to};

    #[test]
    fn substring_find_offsets() {
        // bytes: x x b c b c  -> "bc" at 2 and 4.
        let s = Substring::new(b"bc");
        assert_eq!(s.find(b"xxbcbc", 0), Some(2));
        // Starting past the first hit returns the next absolute offset.
        assert_eq!(s.find(b"xxbcbc", 3), Some(4));
        assert_eq!(s.find(b"xxbcbc", 4), Some(4));
        // No occurrence.
        assert_eq!(s.find(b"zzzz", 0), None);
        // `from` past the end returns `None` (not a panic).
        assert_eq!(s.find(b"ab", 5), None);
    }

    #[test]
    fn substring_find_empty_needle_at_end() {
        // Empty needle matches at every position including the end; the only
        // input distinguishing `> len` from `>= len`.
        let s = Substring::new(b"");
        assert_eq!(s.find(b"ab", 2), Some(2));
        assert_eq!(s.find(b"ab", 0), Some(0));
    }

    #[test]
    fn substring_count_is_non_overlapping() {
        assert_eq!(Substring::new(b"aa").count(b"aaaaa", 2), 2);
        assert_eq!(Substring::new(b"a").count(b"banana", 1), 3);
        assert_eq!(Substring::new(b"xyz").count(b"abc", 3), 0);
    }

    #[test]
    fn scan_to_one_two_three_and_many_stops() {
        // One stop byte.
        assert_eq!(scan_to(b"a,b,c", 0, b","), 1);
        assert_eq!(scan_to(b"a,b,c", 2, b","), 3);
        // Two stop bytes.
        assert_eq!(scan_to(b"a.b,c", 0, b".,"), 1);
        // Three stop bytes.
        assert_eq!(scan_to(b"ab!c.d,e", 0, b"!.,"), 2);
        // Four+ stop bytes (the general `_` arm).
        assert_eq!(scan_to(b"abcdz", 0, b"wxyz"), 4);
        // No stop found -> returns the haystack length.
        assert_eq!(scan_to(b"abc", 0, b","), 3);
        // Found at a non-zero `from`.
        assert_eq!(scan_to(b"xx,y", 1, b","), 2);
    }

    #[test]
    fn scan_to_tolerates_from_past_the_end() {
        // The trailing class-pair prefilter floors `from` at 1 because its second
        // class needs a preceding byte, which put `from` past the end on an empty
        // haystack and panicked on the slice. `from >= len` has no stop byte after
        // it by definition, so it reports the length like any other exhausted scan.
        for stops in [&b","[..], &b".,"[..], &b"!.,"[..], &b"wxyz"[..]] {
            assert_eq!(scan_to(b"", 0, stops), 0);
            assert_eq!(scan_to(b"", 1, stops), 0);
            assert_eq!(scan_to(b"abc", 3, stops), 3);
            assert_eq!(scan_to(b"abc", 99, stops), 3);
        }
    }

    #[test]
    fn contains_byte_finds_presence_and_absence() {
        assert!(contains_byte(b"abc", 0, b'b'));
        assert!(!contains_byte(b"abc", 2, b'b'));
        assert!(!contains_byte(b"abc", 0, b'x'));
    }

    #[test]
    fn scan_back_to_one_two_three_and_many_candidates() {
        assert_eq!(scan_back_to(b"a,b,c", 0, 5, b","), Some(3));
        assert_eq!(scan_back_to(b"a,b,c", 0, 3, b","), Some(1));
        assert_eq!(scan_back_to(b"a.b,c", 0, 5, b".,"), Some(3));
        assert_eq!(scan_back_to(b"ab!c.d,e", 0, 8, b"!.,"), Some(6));
        assert_eq!(scan_back_to(b"abcdz", 0, 5, b"wxyz"), Some(4));
        assert_eq!(scan_back_to(b"xx,y", 1, 2, b","), None);
    }

    #[test]
    fn scan_back_to_clamps_bounds() {
        assert_eq!(scan_back_to(b"ab,c", 0, 99, b","), Some(2));
        assert_eq!(scan_back_to(b"ab,c", 99, 99, b","), None);
        assert_eq!(scan_back_to(b"", 0, 1, b","), None);
    }
}
