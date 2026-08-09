use super::Substring;
use alloc::boxed::Box;
use alloc::vec::Vec;
/// Fixed suffix and ordered finite prefixes separated by Unicode whitespace.
#[doc(hidden)]
#[derive(Debug)]
pub struct SharedSuffixPhraseSet {
    prefixes: Vec<Box<[u8]>>,
    suffix: Box<[u8]>,
    finder: Substring,
    whitespace_min: usize,
}

impl SharedSuffixPhraseSet {
    /// Build a shared-suffix phrase parser.
    #[must_use]
    pub fn new(prefixes: &[&[u8]], suffix: &'static [u8], whitespace_min: usize) -> Self {
        Self {
            prefixes: prefixes
                .iter()
                .map(|prefix| prefix.to_vec().into_boxed_slice())
                .collect(),
            suffix: suffix.into(),
            finder: Substring::new(suffix),
            whitespace_min,
        }
    }
}

/// Count shared-suffix phrases by scanning the suffix once and parsing backward.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_shared_suffix_phrases(
    bytes: &[u8],
    set: &SharedSuffixPhraseSet,
    whitespace: fn(char) -> bool,
    start_boundary: fn(&[u8], usize) -> bool,
    end_boundary: fn(&[u8], usize) -> bool,
) -> usize {
    let mut count = 0;
    let mut from = 0;
    while let Some(suffix_start) = set.finder.find(bytes, from) {
        let end = suffix_start + set.suffix.len();
        if !end_boundary(bytes, end) {
            from = suffix_start + 1;
            continue;
        }
        let mut prefix_end = suffix_start;
        let mut spaces = 0;
        while prefix_end > 0 {
            let previous = crate::helpers::prev_char_boundary(bytes, prefix_end);
            let (character, _) = crate::helpers::decode_char(bytes, previous);
            if !whitespace(character) {
                break;
            }
            prefix_end = previous;
            spaces += 1;
        }
        if spaces < set.whitespace_min {
            from = suffix_start + 1;
            continue;
        }
        let matched_start = set
            .prefixes
            .iter()
            .filter_map(|prefix| {
                let start = prefix_end.checked_sub(prefix.len())?;
                (bytes[start..prefix_end] == **prefix && start_boundary(bytes, start))
                    .then_some(start)
            })
            .min();
        if matched_start.is_some() {
            count += 1;
            from = end;
        } else {
            from = suffix_start + 1;
        }
    }
    count
}
