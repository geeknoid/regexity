/// Tail accepted after a literal placeholder opener.
#[doc(hidden)]
#[derive(Debug)]
pub enum PlaceholderTail {
    /// Consume bytes up to the first excluded byte, then require `terminator`.
    Excluded {
        /// Byte excluded from the body.
        excluded: u8,
        /// Literal closer beginning with `excluded`.
        terminator: &'static [u8],
    },
    /// Consume a required class byte and then a greedy class run.
    Class {
        /// Membership mask for the first tail byte.
        first_mask: u128,
        /// Membership mask for the remaining tail bytes.
        rest_mask: u128,
        /// Minimum number of remaining tail bytes.
        rest_min: usize,
        /// Maximum number of remaining tail bytes.
        rest_max: usize,
        /// Literal required after the greedy class run.
        terminator: &'static [u8],
    },
}

/// One literal opener and branch-specific placeholder tail.
#[doc(hidden)]
#[derive(Debug)]
pub struct PlaceholderBranch {
    /// Literal bytes required at the candidate start.
    pub prefix: &'static [u8],
    /// Tail accepted after `prefix`.
    pub tail: PlaceholderTail,
}

/// Fixed candidate scanner and precomputed branch groups for placeholder alternatives.
#[doc(hidden)]
#[derive(Debug)]
pub struct PlaceholderScanner<const N: usize> {
    scanner: super::super::simd::FixedByteSetScanner<N>,
    opener_index: [u8; 128],
    group_starts: [usize; N],
    group_lens: [usize; N],
    second_masks: [u128; N],
    second_required: [bool; N],
}

impl<const N: usize> PlaceholderScanner<N> {
    /// Build fixed opener and branch metadata once.
    #[must_use]
    pub fn new(openers: [u8; N], branches: &[PlaceholderBranch]) -> Self {
        let mut opener_index = [u8::MAX; 128];
        let mut group_starts = [0usize; N];
        let mut group_lens = [0usize; N];
        let mut second_masks = [0u128; N];
        let mut second_required = [true; N];
        let mut required_seconds = [0u8; N];
        for (index, &opener) in openers.iter().enumerate() {
            opener_index[opener as usize] = index as u8;
            let first = branches.partition_point(|branch| branch.prefix[0] < opener);
            let len = branches[first..].partition_point(|branch| branch.prefix[0] == opener);
            group_starts[index] = first;
            group_lens[index] = len;
            for branch in &branches[first..first + len] {
                if let Some(&second) = branch.prefix.get(1) {
                    second_masks[index] |= 1u128 << second;
                } else {
                    second_required[index] = false;
                }
            }
            if second_required[index] && second_masks[index].is_power_of_two() {
                required_seconds[index] = second_masks[index].trailing_zeros() as u8;
            }
        }
        Self {
            scanner: super::super::simd::FixedByteSetScanner::new_with_required_seconds(
                openers,
                required_seconds,
            ),
            opener_index,
            group_starts,
            group_lens,
            second_masks,
            second_required,
        }
    }
}

/// Count placeholder/template alternatives from merged opener candidates.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_placeholders(
    bytes: &[u8],
    first_bytes: &[u8],
    branches: &[PlaceholderBranch],
) -> usize {
    count_placeholders_with(bytes, branches, |haystack| {
        find_placeholder_candidate(haystack, first_bytes)
    })
}

/// Deterministic fixed-byte-set variant of [`count_placeholders`].
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_placeholders_fixed<const N: usize>(
    bytes: &[u8],
    scanner: &PlaceholderScanner<N>,
    branches: &[PlaceholderBranch],
) -> usize {
    let mut count = 0;
    let mut missing_excluded = 0u128;
    let mut candidates = scanner.scanner.matches(bytes);
    while let Some(start) = candidates.next() {
        let candidate = bytes[start];
        let opener_index = scanner.opener_index[candidate as usize] as usize;
        if scanner.second_required[opener_index]
            && bytes.get(start + 1).is_none_or(|&second| {
                second >= 128 || scanner.second_masks[opener_index] >> second & 1 == 0
            })
        {
            candidates.advance_to(start + 1);
            continue;
        }
        let first = scanner.group_starts[opener_index];
        let group = &branches[first..first + scanner.group_lens[opener_index]];
        if let Some(end) = placeholder_end_in_group(bytes, start, group, &mut missing_excluded) {
            count += 1;
            candidates.advance_to(end);
        } else {
            candidates.advance_to(start + 1);
        }
    }
    count
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
#[inline(always)]
fn count_placeholders_with(
    bytes: &[u8],
    branches: &[PlaceholderBranch],
    mut find: impl FnMut(&[u8]) -> Option<usize>,
) -> usize {
    let mut state = super::super::count_kernel::ForwardCount::new();
    let mut missing_excluded = 0u128;
    while state.from() < bytes.len() {
        let Some(offset) = find(&bytes[state.from()..]) else {
            break;
        };
        let start = state.from() + offset;
        let candidate_byte = bytes[start];
        let first_branch = branches.partition_point(|branch| branch.prefix[0] < candidate_byte);
        let group_len =
            branches[first_branch..].partition_point(|branch| branch.prefix[0] == candidate_byte);
        let group = &branches[first_branch..first_branch + group_len];
        if let Some(end) = placeholder_end_in_group(bytes, start, group, &mut missing_excluded) {
            state.accept_nonempty(start, end);
        } else {
            state.reject_byte(start);
        }
    }
    state.finish()
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
#[inline(always)]
fn placeholder_end_in_group(
    bytes: &[u8],
    start: usize,
    branches: &[PlaceholderBranch],
    missing_excluded: &mut u128,
) -> Option<usize> {
    for branch in branches {
        if bytes[start..].starts_with(branch.prefix)
            && let Some(end) = placeholder_tail_end(
                bytes,
                start + branch.prefix.len(),
                &branch.tail,
                missing_excluded,
            )
        {
            return Some(end);
        }
    }
    None
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
#[inline(always)]
fn find_placeholder_candidate(bytes: &[u8], first_bytes: &[u8]) -> Option<usize> {
    match first_bytes {
        [first] => crate::helpers::simd::memchr(*first, bytes),
        [first, second] => crate::helpers::simd::memchr2(*first, *second, bytes),
        [first, second, third] => crate::helpers::simd::memchr3(*first, *second, *third, bytes),
        _ => bytes.iter().position(|byte| first_bytes.contains(byte)),
    }
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
#[inline(always)]
fn placeholder_tail_end(
    bytes: &[u8],
    start: usize,
    tail: &PlaceholderTail,
    missing_excluded: &mut u128,
) -> Option<usize> {
    match tail {
        PlaceholderTail::Excluded {
            excluded,
            terminator,
        } => {
            let bit = 1u128 << excluded;
            if *missing_excluded & bit != 0 {
                return None;
            }
            let Some(offset) = crate::helpers::simd::memchr(*excluded, bytes.get(start..)?) else {
                *missing_excluded |= bit;
                return None;
            };
            let terminator_start = start + offset;
            bytes[terminator_start..]
                .starts_with(terminator)
                .then_some(terminator_start + terminator.len())
        }
        PlaceholderTail::Class {
            first_mask,
            rest_mask,
            rest_min,
            rest_max,
            terminator,
        } => {
            let first = *bytes.get(start)?;
            if first >= 128 || (first_mask >> first) & 1 == 0 {
                return None;
            }
            let minimum_end = start.checked_add(1 + rest_min)?;
            let mut at = start + 1;
            let mut consumed = 0;
            while at < bytes.len() && consumed < *rest_max {
                let byte = bytes[at];
                if byte >= 128 || (rest_mask >> byte) & 1 == 0 {
                    break;
                }
                at += 1;
                consumed += 1;
            }
            if consumed < *rest_min {
                return None;
            }
            if terminator.is_empty() {
                return Some(at);
            }
            loop {
                if at >= minimum_end && bytes[at..].starts_with(terminator) {
                    return Some(at + terminator.len());
                }
                if at == minimum_end {
                    return None;
                }
                at -= 1;
            }
        }
    }
}
