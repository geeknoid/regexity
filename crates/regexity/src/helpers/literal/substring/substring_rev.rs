use super::{mem, sampled_probe, substring_probe_frequency};

/// Reusable reverse substring searcher for a fixed needle, built once per
/// pattern via `OnceLock` like [`Substring`](super::Substring).
///
/// A search first walks the needle's rarest byte with `memrchr` and verifies
/// each hit. Once the hits turn out dense it hands the rest of the window to
/// the Two-Way searcher, so the cost stays linear.
#[derive(Debug)]
pub struct SubstringRev {
    finder: memchr::memmem::FinderRev<'static>,
    needle: &'static [u8],
    probe: Option<(u8, usize)>,
}

impl SubstringRev {
    /// Build a reverse searcher for a `'static` needle, borrowing it.
    #[must_use]
    pub fn new(needle: &'static [u8]) -> Self {
        Self {
            finder: memchr::memmem::FinderRev::new(needle),
            needle,
            probe: needle
                .iter()
                .copied()
                .enumerate()
                .min_by_key(|(_, byte)| substring_probe_frequency(*byte))
                .map(|(offset, byte)| (byte, offset)),
        }
    }

    /// The start of the last occurrence that lies entirely within `floor..before`.
    #[inline]
    #[must_use]
    pub fn rfind(&self, bytes: &[u8], floor: usize, before: usize) -> Option<usize> {
        let haystack = bytes.get(floor..before)?;
        let len = self.needle.len();
        let Some(mut probe) = self.probe else {
            return self.finder.rfind(haystack).map(|index| index + floor);
        };
        // A candidate start `s` puts the probe byte at `s + offset`.
        let mut starts_end = (haystack.len() + 1).checked_sub(len)?;
        let mut resampled = false;
        let mut candidates = 0;
        let mut previous = None;
        loop {
            let (byte, offset) = probe;
            let start =
                crate::helpers::simd::memrchr(byte, &haystack[offset..offset + starts_end])?;
            candidates += 1;
            if candidates == 16 && previous.is_some_and(|previous: usize| previous - start <= 8) {
                let window = &haystack[..start + len];
                // The probe byte is common here, so try once more with the
                // needle byte that is rarest in the text just searched.
                if !mem::replace(&mut resampled, true)
                    && let Some((byte, offset, seen)) =
                        sampled_probe(self.needle, &window[window.len().saturating_sub(512)..])
                    && seen < 5
                {
                    probe = (byte, offset);
                    candidates = 0;
                    previous = None;
                    starts_end = start + 1;
                    continue;
                }
                return self.finder.rfind(window).map(|index| index + floor);
            }
            previous = Some(start);
            if haystack[start..].starts_with(self.needle) {
                return Some(start + floor);
            }
            starts_end = start;
        }
    }
}
