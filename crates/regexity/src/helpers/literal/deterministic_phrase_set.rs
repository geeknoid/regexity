use core::array;
use core::iter;
use core::mem;

use super::Substring;
use super::keyword_phrase_candidate_set::WordRunSkip;
use super::literal_set::short_prefix_matches;
use alloc::vec::Vec;
/// One exact phrase with an optional greedy Unicode-whitespace tail.
#[doc(hidden)]
#[derive(Debug)]
pub struct DeterministicPhraseBranch {
    /// Exact phrase bytes.
    pub literal: &'static [u8],
    /// Minimum trailing whitespace scalars.
    pub whitespace_min: usize,
    /// Whether trailing whitespace is consumed greedily without a maximum.
    pub whitespace_unbounded: bool,
}

/// The most branch literals the dense fallback fingerprints.
const MAX_DENSE_BRANCHES: usize = 32;

/// The bytes the short dense fingerprint covers. Each extra byte costs a mask
/// per vector, while the verification that follows every hit is exact anyway.
const FINGERPRINT_LEN: usize = 3;

/// The short fingerprint hands over to the whole-literal one once it has
/// returned at least this many false hits...
const FINGERPRINT_MIN_MISSES: usize = 4;

/// ...at a rate of at least one per this many bytes. A hit returned from the
/// search costs about two hundred instructions, while the whole-literal
/// search rejects most of them internally but costs a quarter more per byte.
const FINGERPRINT_MISS_SPACING: usize = 1024;

/// The byte scan hands over to the dense fallback once it has rejected at
/// least this many candidates...
const DENSE_MIN_REJECTIONS: usize = 8;

/// ...at a rate of at least one per this many bytes. A rejection costs about a
/// hundred instructions, against about one per byte for the fingerprint.
const DENSE_REJECTION_SPACING: usize = 128;

/// Fixed candidate stream and ordered branches for deterministic phrases.
#[doc(hidden)]
#[derive(Debug)]
pub struct DeterministicPhraseSet<const N: usize> {
    scanner: crate::helpers::FixedByteSetScanner<N>,
    opener_index: [u8; 128],
    group_starts: [usize; N],
    group_lens: [usize; N],
    common_lens: [usize; N],
    candidate_offset: usize,
    common_finders: Option<Vec<Substring>>,
    packed: Option<aho_corasick::packed::Searcher>,
    /// A fingerprint over the first bytes of the branch literals, which the
    /// byte scan hands over to once its rejected candidates prove dense.
    dense: Option<aho_corasick::packed::Searcher>,
    /// The opener group of each `dense` pattern.
    dense_groups: Vec<u8>,
    /// A fingerprint over the whole branch literals, which `dense` hands over
    /// to once its false hits prove dense.
    dense_full: Option<aho_corasick::packed::Searcher>,
    /// The opener group of each `dense_full` pattern.
    dense_full_groups: Vec<u8>,
    branches: Vec<DeterministicPhraseBranch>,
    /// The first sixteen bytes of each branch, little-endian, and the mask of
    /// those within its literal, so one load rejects most candidates.
    prefixes: Vec<(u128, u128)>,
}

impl<const N: usize> DeterministicPhraseSet<N> {
    #[expect(
        clippy::too_many_lines,
        reason = "one lowering or scanner keeps its mutually dependent grammar branches together"
    )]
    /// Build a deterministic phrase set grouped by opener byte.
    #[must_use]
    pub fn new(openers: [u8; N], branches: &[DeterministicPhraseBranch]) -> Self {
        let mut grouped = Vec::with_capacity(branches.len());
        let mut opener_index = [u8::MAX; 128];
        let mut group_starts = [0usize; N];
        let mut group_lens = [0usize; N];
        let mut common_lens = [0usize; N];
        for (index, &opener) in openers.iter().enumerate() {
            group_starts[index] = grouped.len();
            grouped.extend(
                branches
                    .iter()
                    .filter(|branch| branch.literal[0] == opener)
                    .map(|branch| DeterministicPhraseBranch {
                        literal: branch.literal,
                        whitespace_min: branch.whitespace_min,
                        whitespace_unbounded: branch.whitespace_unbounded,
                    }),
            );
            group_lens[index] = grouped.len() - group_starts[index];
            let group = &grouped[group_starts[index]..];
            common_lens[index] = (1..=group
                .iter()
                .map(|branch| branch.literal.len())
                .min()
                .expect("each opener has at least one grouped branch"))
                .take_while(|&length| {
                    group
                        .iter()
                        .all(|branch| branch.literal[..length] == group[0].literal[..length])
                })
                .last()
                .unwrap_or(1);
        }
        let candidate_offset = (0..common_lens.iter().copied().min().unwrap_or(1))
            .rev()
            .find(|&offset| {
                let mut seen = [false; 128];
                (0..N).all(|index| {
                    let byte = grouped[group_starts[index]].literal[offset];
                    byte.is_ascii()
                        && !byte.is_ascii_whitespace()
                        && !mem::replace(&mut seen[byte as usize], true)
                })
            })
            .unwrap_or(0);
        let candidate_bytes =
            array::from_fn(|index| grouped[group_starts[index]].literal[candidate_offset]);
        let required_seconds = array::from_fn(|index| {
            let common_len = common_lens[index];
            if candidate_offset + 1 < common_len {
                grouped[group_starts[index]].literal[candidate_offset + 1]
            } else {
                0
            }
        });
        // A group whose branches diverge right after the candidate byte still
        // limits the byte that follows it.
        let second_sets: [Vec<u8>; N] = array::from_fn(|index| {
            let group = &grouped[group_starts[index]..][..group_lens[index]];
            if required_seconds[index] != 0
                || group
                    .iter()
                    .any(|branch| branch.literal.len() <= candidate_offset + 1)
            {
                return Vec::new();
            }
            let mut seconds: Vec<u8> = group
                .iter()
                .map(|branch| branch.literal[candidate_offset + 1])
                .collect();
            seconds.sort_unstable();
            seconds.dedup();
            seconds
        });
        for (index, &candidate) in candidate_bytes.iter().enumerate() {
            opener_index[candidate as usize] = index as u8;
        }
        let common_finders = (common_lens.iter().copied().min().unwrap_or(0) >= 6).then(|| {
            (0..N)
                .map(|index| {
                    let literal = grouped[group_starts[index]].literal;
                    Substring::new(&literal[..common_lens[index]])
                })
                .collect()
        });
        // A single candidate byte restarts the scan at every occurrence, so a
        // run of it costs a call per byte. A multi-byte fingerprint over the
        // shared prefixes rejects such runs in bulk.
        let packed = (common_finders.is_none()
            && common_lens.iter().copied().min().unwrap_or(0) >= 3)
            .then(|| {
                aho_corasick::packed::Searcher::new(
                    (0..N).map(|index| &grouped[group_starts[index]].literal[..common_lens[index]]),
                )
            })
            .flatten();
        // A group sharing too short a prefix still has whole branch literals
        // long enough to fingerprint. That search costs more per byte than a
        // scan for rare candidate bytes, so it serves only as a fallback.
        let mut dense_groups = Vec::new();
        let dense = (common_finders.is_none()
            && packed.is_none()
            && grouped.len() <= MAX_DENSE_BRANCHES
            && grouped
                .iter()
                .all(|branch| branch.literal.len() >= FINGERPRINT_LEN))
        .then(|| {
            let mut fingerprints: Vec<&[u8]> = Vec::with_capacity(grouped.len());
            for index in 0..N {
                for branch in &grouped[group_starts[index]..][..group_lens[index]] {
                    let fingerprint = &branch.literal[..FINGERPRINT_LEN];
                    if !fingerprints.contains(&fingerprint) {
                        fingerprints.push(fingerprint);
                        dense_groups.push(index as u8);
                    }
                }
            }
            aho_corasick::packed::Searcher::new(fingerprints)
        })
        .flatten();
        let (dense_full, dense_full_groups) = if dense.is_some() {
            (
                aho_corasick::packed::Searcher::new(grouped.iter().map(|branch| branch.literal)),
                (0..N)
                    .flat_map(|index| iter::repeat_n(index as u8, group_lens[index]))
                    .collect(),
            )
        } else {
            dense_groups = Vec::new();
            (None, Vec::new())
        };
        let prefixes = grouped
            .iter()
            .map(|branch| {
                let len = branch.literal.len().min(16);
                let mut word = [0; 16];
                word[..len].copy_from_slice(&branch.literal[..len]);
                (u128::from_le_bytes(word), u128::MAX >> (128 - 8 * len))
            })
            .collect();
        Self {
            scanner: crate::helpers::FixedByteSetScanner::new_with_second_sets(
                candidate_bytes,
                required_seconds,
                second_sets.each_ref().map(Vec::as_slice),
            ),
            opener_index,
            group_starts,
            group_lens,
            common_lens,
            candidate_offset,
            common_finders,
            packed,
            dense,
            dense_groups,
            dense_full,
            dense_full_groups,
            branches: grouped,
            prefixes,
        }
    }

    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    /// Whether some branch of group `opener_index` may start at `start`,
    /// judged from the sixteen bytes there.
    #[inline(always)]
    fn may_start(&self, bytes: &[u8], opener_index: usize, start: usize) -> bool {
        let Some(window) = bytes.get(start..start + 16) else {
            return true;
        };
        let window = u128::from_le_bytes(window.try_into().expect("sixteen-byte window"));
        let first = self.group_starts[opener_index];
        self.prefixes[first..first + self.group_lens[opener_index]]
            .iter()
            .any(|&(value, mask)| window & mask == value)
    }
}

/// Count exact deterministic phrases from one fixed candidate stream.
///
/// `word_start` states that `start_boundary` is a word-boundary flavor, so a
/// failed start skips the rest of its ASCII word run (see [`WordRunSkip`]).
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_deterministic_phrases<const N: usize>(
    bytes: &[u8],
    set: &DeterministicPhraseSet<N>,
    whitespace: fn(char) -> bool,
    start_boundary: fn(&[u8], usize) -> bool,
    word_start: bool,
    end_boundary: fn(&[u8], usize) -> bool,
) -> usize {
    let mut count = 0;
    if let Some(finders) = &set.common_finders {
        let mut word_runs = WordRunSkip::new(word_start, false, true);
        let mut next: [Option<usize>; N] = array::from_fn(|index| finders[index].find(bytes, 0));
        while let Some((opener_index, start)) = next
            .iter()
            .enumerate()
            .filter_map(|(index, &start)| start.map(|start| (index, start)))
            .min_by_key(|&(index, start)| (start, index))
        {
            if !start_boundary(bytes, start) {
                next[opener_index] =
                    finders[opener_index].find(bytes, word_runs.next(bytes, start));
                continue;
            }
            if let Some(end) =
                deterministic_phrase_end(bytes, set, opener_index, start, whitespace, end_boundary)
            {
                count += 1;
                for index in 0..N {
                    // Future hits remain valid, and exhausted streams stay exhausted.
                    if next[index].is_some_and(|candidate| candidate < end) {
                        next[index] = finders[index].find(bytes, end);
                    }
                }
            } else {
                next[opener_index] = finders[opener_index].find(bytes, start + 1);
            }
        }
        return count;
    }
    if let Some(packed) = &set.packed {
        let phrases = PackedPhrases {
            searcher: packed,
            groups: None,
            fallback: None,
            whitespace,
            start_boundary,
            word_start,
            end_boundary,
        };
        return phrases.count(bytes, set, 0);
    }
    let mut word_runs = WordRunSkip::new(word_start, false, false);
    let mut candidates = set.scanner.matches(bytes);
    let mut rejected = 0usize;
    while let Some(candidate) = candidates.next() {
        let Some(start) = candidate.checked_sub(set.candidate_offset) else {
            continue;
        };
        let opener_index = set.opener_index[bytes[candidate] as usize] as usize;
        if set.may_start(bytes, opener_index, start) {
            if start_boundary(bytes, start) {
                if let Some(end) = deterministic_phrase_end(
                    bytes,
                    set,
                    opener_index,
                    start,
                    whitespace,
                    end_boundary,
                ) {
                    count += 1;
                    candidates
                        .advance_to(end.saturating_add(set.candidate_offset).min(bytes.len()));
                    continue;
                }
            } else if word_start {
                let resume = word_runs.next(bytes, start);
                candidates.advance_to(resume.saturating_add(set.candidate_offset).min(bytes.len()));
            }
        }
        rejected += 1;
        if rejected >= DENSE_MIN_REJECTIONS
            && rejected.saturating_mul(DENSE_REJECTION_SPACING) >= candidate
            && let Some(dense) = &set.dense
        {
            // Every skipped start was rejected or lies inside a counted match.
            let phrases = PackedPhrases {
                searcher: dense,
                groups: Some(&set.dense_groups),
                fallback: set
                    .dense_full
                    .as_ref()
                    .map(|full| (full, &*set.dense_full_groups)),
                whitespace,
                start_boundary,
                word_start,
                end_boundary,
            };
            let resume = candidates.position() - set.candidate_offset;
            return count + phrases.count_out_of_line(bytes, set, resume);
        }
    }
    count
}

/// A phrase count driven by a packed fingerprint search.
struct PackedPhrases<'a> {
    searcher: &'a aho_corasick::packed::Searcher,
    /// The opener group of each pattern, or `None` when pattern `i` is group `i`.
    groups: Option<&'a [u8]>,
    /// A slower search with fewer false hits, and its groups, to hand over to
    /// once false hits prove dense.
    fallback: Option<(&'a aho_corasick::packed::Searcher, &'a [u8])>,
    whitespace: fn(char) -> bool,
    start_boundary: fn(&[u8], usize) -> bool,
    word_start: bool,
    end_boundary: fn(&[u8], usize) -> bool,
}

impl PackedPhrases<'_> {
    /// [`Self::count`] kept out of line, for the rare hand-over from the byte
    /// scan, so it does not crowd the scan loop.
    #[inline(never)]
    fn count_out_of_line<const N: usize>(
        &self,
        bytes: &[u8],
        set: &DeterministicPhraseSet<N>,
        from: usize,
    ) -> usize {
        self.count(bytes, set, from)
    }

    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    #[inline(always)]
    fn count<const N: usize>(
        &self,
        bytes: &[u8],
        set: &DeterministicPhraseSet<N>,
        mut from: usize,
    ) -> usize {
        let mut count = 0;
        let mut word_runs = WordRunSkip::new(self.word_start, false, true);
        let (mut searcher, mut groups, mut fallback) = (self.searcher, self.groups, self.fallback);
        let entry = from;
        let mut misses = 0usize;
        while let Some(found) = searcher.find_in(bytes, aho_corasick::Span::from(from..bytes.len()))
        {
            let start = found.start();
            let pattern = found.pattern().as_usize();
            let group = groups.map_or(pattern, |groups| usize::from(groups[pattern]));
            if !set.may_start(bytes, group, start) {
                from = start + 1;
                misses += 1;
                if misses >= FINGERPRINT_MIN_MISSES
                    && misses.saturating_mul(FINGERPRINT_MISS_SPACING) >= start - entry
                    && let Some((full, full_groups)) = fallback.take()
                {
                    searcher = full;
                    groups = Some(full_groups);
                }
                continue;
            }
            if !(self.start_boundary)(bytes, start) {
                from = word_runs.next(bytes, start);
                continue;
            }
            if let Some(end) = deterministic_phrase_end(
                bytes,
                set,
                group,
                start,
                self.whitespace,
                self.end_boundary,
            ) {
                count += 1;
                from = end;
            } else {
                from = start + 1;
            }
        }
        count
    }
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
#[inline(always)]
fn deterministic_phrase_end<const N: usize>(
    bytes: &[u8],
    set: &DeterministicPhraseSet<N>,
    opener_index: usize,
    start: usize,
    whitespace: fn(char) -> bool,
    end_boundary: fn(&[u8], usize) -> bool,
) -> Option<usize> {
    let first = set.group_starts[opener_index];
    let group = &set.branches[first..first + set.group_lens[opener_index]];
    let common_len = set.common_lens[opener_index];
    if !short_prefix_matches(&bytes[start..], &group[0].literal[..common_len]) {
        return None;
    }
    for branch in group {
        if !short_prefix_matches(&bytes[start + common_len..], &branch.literal[common_len..]) {
            continue;
        }
        let mut end = start + branch.literal.len();
        let mut consumed = 0;
        if branch.whitespace_unbounded {
            while end < bytes.len() {
                let byte = bytes[end];
                if byte < 0x80 {
                    if !whitespace(char::from(byte)) {
                        break;
                    }
                    end += 1;
                } else {
                    let (character, width) = crate::helpers::decode_char(bytes, end);
                    if !whitespace(character) {
                        break;
                    }
                    end += width;
                }
                consumed += 1;
            }
        }
        if consumed >= branch.whitespace_min && end_boundary(bytes, end) {
            return Some(end);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{DeterministicPhraseBranch, DeterministicPhraseSet, count_deterministic_phrases};
    #[test]
    fn deterministic_phrase_streams_preserve_boundaries_and_whitespace() {
        let set = DeterministicPhraseSet::new(
            [b'a', b'o'],
            &[
                DeterministicPhraseBranch {
                    literal: b"alpha!",
                    whitespace_min: 1,
                    whitespace_unbounded: true,
                },
                DeterministicPhraseBranch {
                    literal: b"omega!",
                    whitespace_min: 0,
                    whitespace_unbounded: false,
                },
            ],
        );
        assert!(set.common_finders.is_some());
        let reference = regex::Regex::new(r"\balpha!\s+|\bomega!")
            .expect("test fixture must compile or produce the expected match");
        for repetitions in [0, 1, 16, 256, 4_096] {
            let haystack = format!(
                "{}xalpha! omega! alpha! omega! alpha!\u{2003} omega! alpha!",
                "alpha!  ".repeat(repetitions),
            );
            assert_eq!(
                count_deterministic_phrases(
                    haystack.as_bytes(),
                    &set,
                    char::is_whitespace,
                    |bytes, at| {
                        at == 0 || (!bytes[at - 1].is_ascii_alphanumeric() && bytes[at - 1] != b'_')
                    },
                    false,
                    |_, _| true,
                ),
                reference.find_iter(&haystack).count(),
            );
        }
        for haystack in [
            "",
            "missing",
            "alpha!",
            "omega!",
            "xalpha! ",
            "alpha!\u{2003}",
        ] {
            assert_eq!(
                count_deterministic_phrases(
                    haystack.as_bytes(),
                    &set,
                    char::is_whitespace,
                    |bytes, at| {
                        at == 0 || (!bytes[at - 1].is_ascii_alphanumeric() && bytes[at - 1] != b'_')
                    },
                    false,
                    |_, _| true,
                ),
                reference.find_iter(haystack).count(),
            );
        }
        assert_eq!(
            count_deterministic_phrases(
                b"alpha! omega! omega!",
                &set,
                char::is_whitespace,
                |_, _| true,
                false,
                |bytes, at| at == bytes.len(),
            ),
            1,
        );
    }

    #[test]
    fn deterministic_phrase_streams_invalidate_overlapping_hits() {
        for literals in [
            [b"alpha!omega!".as_slice(), b"alpha!", b"omega!"],
            [b"alpha!".as_slice(), b"alpha!omega!", b"omega!"],
        ] {
            let branches = literals.map(|literal| DeterministicPhraseBranch {
                literal,
                whitespace_min: 0,
                whitespace_unbounded: false,
            });
            let set = DeterministicPhraseSet::new([b'a', b'o'], &branches);
            assert!(set.common_finders.is_some());
            let pattern = literals
                .iter()
                .map(|literal| {
                    str::from_utf8(literal)
                        .expect("test fixture must compile or produce the expected match")
                })
                .collect::<Vec<_>>()
                .join("|");
            let reference = regex::Regex::new(&pattern)
                .expect("test fixture must compile or produce the expected match");
            for haystack in ["alpha!omega!", "alpha!omega!omega!", "omega!alpha!omega!"] {
                assert_eq!(
                    count_deterministic_phrases(
                        haystack.as_bytes(),
                        &set,
                        char::is_whitespace,
                        |_, _| true,
                        false,
                        |_, _| true,
                    ),
                    reference.find_iter(haystack).count(),
                    "{pattern}: {haystack}",
                );
            }
        }
    }

    #[test]
    #[expect(
        clippy::too_many_lines,
        reason = "the test keeps its table fixture and all dependent assertions together"
    )]
    fn deterministic_phrase_fingerprints_survive_dense_candidate_bytes() {
        let branches = [
            b"espanol".as_slice(),
            "espa\u{f1}ol".as_bytes(),
            b"spanish",
            b"castellano",
            b"spa",
        ]
        .map(|literal| DeterministicPhraseBranch {
            literal,
            whitespace_min: 0,
            whitespace_unbounded: false,
        });
        let set = DeterministicPhraseSet::new([b'c', b'e', b's'], &branches);
        assert!(set.common_finders.is_none());
        #[cfg(all(feature = "std", target_arch = "x86_64"))]
        if std::is_x86_feature_detected!("ssse3") {
            assert!(set.packed.is_some());
        }
        let reference = regex::Regex::new(r"\b(?:espanol|espa\u{f1}ol|spanish|castellano|spa)\b")
            .expect("test fixture must compile or produce the expected match");
        let boundary = |bytes: &[u8], at: usize| {
            let word = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_' || byte >= 0x80;
            (at > 0 && word(bytes[at - 1])) != (at < bytes.len() && word(bytes[at]))
        };
        for haystack in [
            "a".repeat(4_096),
            "s".repeat(4_096),
            "spa ".repeat(64),
            "spaspa spanish espanol espa\u{f1}ol castellano spa".into(),
            "xspa spax espa castellan castellano".into(),
            String::new(),
        ] {
            for word_start in [false, true] {
                assert_eq!(
                    count_deterministic_phrases(
                        haystack.as_bytes(),
                        &set,
                        |_| false,
                        boundary,
                        word_start,
                        boundary,
                    ),
                    reference.find_iter(&haystack).count(),
                    "{haystack:.40} word_start={word_start}",
                );
            }
        }

        // A one-byte shared prefix leaves the whole literals to fingerprint
        // once dense candidates are rejected, and a two-byte branch leaves only
        // the candidate bytes.
        for (literals, dense) in [
            (
                &[b"WEB-DL".as_slice(), b"BRRip", b"BluRay", b"Download"][..],
                true,
            ),
            (
                &[
                    b"WEB-DL".as_slice(),
                    b"BRRip",
                    b"BluRay",
                    b"Download",
                    b"DL",
                ][..],
                false,
            ),
        ] {
            let branches = literals
                .iter()
                .map(|&literal| DeterministicPhraseBranch {
                    literal,
                    whitespace_min: 0,
                    whitespace_unbounded: false,
                })
                .collect::<Vec<_>>();
            let set = DeterministicPhraseSet::new([b'B', b'D', b'W'], &branches);
            assert!(set.common_finders.is_none() && set.packed.is_none());
            if !dense {
                assert!(set.dense.is_none());
            }
            #[cfg(all(feature = "std", target_arch = "x86_64"))]
            if dense && std::is_x86_feature_detected!("ssse3") {
                assert!(set.dense.is_some());
            }
            let pattern = literals
                .iter()
                .map(|literal| {
                    str::from_utf8(literal)
                        .expect("test fixture must compile or produce the expected match")
                })
                .collect::<Vec<_>>()
                .join("|");
            let reference = regex::Regex::new(&format!(r"\b(?:{pattern})\b"))
                .expect("test fixture must compile or produce the expected match");
            for haystack in [
                "Download".repeat(512),
                format!("{} Download", "Download".repeat(40)),
                format!("{}-BRRip", "xBluRay".repeat(30)),
                "BRRipBluRay BluRay WEB-DL\u{e9}WEB-DL WEB-DL DL xDL".into(),
                "BBBBBBBB-BluRay".into(),
                format!("{} BluRay", "\u{e9}Download".repeat(20)),
            ] {
                for word_start in [false, true] {
                    assert_eq!(
                        count_deterministic_phrases(
                            haystack.as_bytes(),
                            &set,
                            |_| false,
                            boundary,
                            word_start,
                            boundary,
                        ),
                        reference.find_iter(&haystack).count(),
                        "{pattern} {haystack:.40} len={} word_start={word_start}",
                        haystack.len(),
                    );
                }
            }
        }
    }

    #[test]
    fn deterministic_phrase_fingerprints_hand_over_to_whole_literals() {
        // "Blu" fingerprints two branches, so the whole-literal search numbers
        // its patterns differently from the fingerprint search.
        let literals = [
            b"BRRip".as_slice(),
            b"BluRay",
            b"BluDisc",
            b"Download",
            b"WEB-DL",
        ];
        let branches = literals.map(|literal| DeterministicPhraseBranch {
            literal,
            whitespace_min: 0,
            whitespace_unbounded: false,
        });
        let set = DeterministicPhraseSet::new([b'B', b'D', b'W'], &branches);
        assert!(set.common_finders.is_none() && set.packed.is_none());
        #[cfg(all(feature = "std", target_arch = "x86_64"))]
        if std::is_x86_feature_detected!("ssse3") {
            assert!(set.dense.is_some() && set.dense_full.is_some());
        }
        let reference = regex::Regex::new(r"\b(?:BRRip|BluRay|BluDisc|Download|WEB-DL)\b")
            .expect("test fixture must compile or produce the expected match");
        let boundary = |bytes: &[u8], at: usize| {
            let word = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_' || byte >= 0x80;
            (at > 0 && word(bytes[at - 1])) != (at < bytes.len() && word(bytes[at]))
        };
        let tail = " Download WEB-DL BluDisc BRRip BluRay Downloa WEB-D";
        for decoys in [8, 40, 400] {
            for decoy in ["BluRa ", "BluDis-", "BRRi Blu "] {
                for haystack in [
                    format!("{}{tail}", decoy.repeat(decoys)),
                    format!("{}{tail}{}", decoy.repeat(decoys), tail.repeat(4)),
                ] {
                    for word_start in [false, true] {
                        assert_eq!(
                            count_deterministic_phrases(
                                haystack.as_bytes(),
                                &set,
                                |_| false,
                                boundary,
                                word_start,
                                boundary,
                            ),
                            reference.find_iter(&haystack).count(),
                            "{decoy:?}×{decoys} len={} word_start={word_start}",
                            haystack.len(),
                        );
                    }
                }
            }
        }
    }
}
