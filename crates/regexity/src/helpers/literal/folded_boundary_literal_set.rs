/// Count Unicode-simple-fold literal alternatives accepted by boundaries at both ends.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_folded_boundary_literals(
    bytes: &[u8],
    set: &super::CiFoldedLiteralSet,
    start_boundary: fn(&[u8], usize) -> bool,
    word_start: bool,
    end_boundary: fn(&[u8], usize) -> bool,
    utf8: bool,
) -> usize {
    if !set.may_match(bytes) {
        return 0;
    }
    let mut count = 0;
    let mut from = 0;
    let mut word_runs = super::keyword_phrase_candidate_set::WordRunSkip::new(
        word_start,
        utf8,
        set.prefers_word_run_windows(),
    );
    while let Some((start, candidate_end, candidate_pattern)) =
        set.find_pattern_for_count(bytes, from)
    {
        if !start_boundary(bytes, start) {
            from = word_runs.next(bytes, start);
            continue;
        }
        let first_pattern = if candidate_pattern == usize::MAX {
            set.folded_at_or_after(bytes, start, 0)
                .map_or(0, |(_, pattern)| pattern)
        } else {
            candidate_pattern
        };
        let mut matched_end = end_boundary(bytes, candidate_end).then_some(candidate_end);
        if matched_end.is_none() {
            let mut pattern = first_pattern + 1;
            while let Some((end, matched_pattern)) = set.folded_at_or_after(bytes, start, pattern) {
                if end_boundary(bytes, end) {
                    matched_end = Some(end);
                    break;
                }
                pattern = matched_pattern + 1;
            }
        }
        if let Some(end) = matched_end {
            count += 1;
            from = end;
        } else {
            from = if utf8 {
                start + crate::helpers::decode_char(bytes, start).1
            } else {
                start + 1
            };
        }
    }
    count
}

/// A deterministic folded finite set for boundary-wrapped count paths.
#[doc(hidden)]
#[derive(Debug)]
pub struct FoldedBoundaryLiteralSet {
    pub(super) set: super::CiFoldedLiteralSet,
}

impl FoldedBoundaryLiteralSet {
    /// Build a folded searcher and its Unicode-fold stream.
    #[must_use]
    pub fn new(literals: &[&str]) -> Self {
        Self {
            set: if literals.iter().all(|literal| literal.len() >= 3) {
                super::CiFoldedLiteralSet::new_stable_teddy(literals)
            } else {
                super::CiFoldedLiteralSet::new(literals, false)
            },
        }
    }
}
