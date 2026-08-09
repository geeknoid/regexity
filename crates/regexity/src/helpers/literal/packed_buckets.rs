//! Orders distinct equal-length prefixes so that the packed searcher's buckets
//! hold similar prefixes.

use alloc::{vec, vec::Vec};

use super::literal_probe_frequency;

/// The searcher's fingerprint covers at most this many leading bytes.
const MAX_MASK_LEN: usize = 4;

/// Improvement passes over pairs of buckets.
const SWAP_PASSES: usize = 4;

/// The nibble sets each fingerprint position of one bucket accepts.
#[derive(Clone, Copy, Default)]
struct Masks {
    low: [u16; MAX_MASK_LEN],
    high: [u16; MAX_MASK_LEN],
}

impl Masks {
    fn add(&mut self, prefix: &[u8], mask_len: usize) {
        for (position, &byte) in prefix.iter().take(mask_len).enumerate() {
            self.low[position] |= 1 << (byte & 0xf);
            self.high[position] |= 1 << (byte >> 4);
        }
    }
}

/// Typical-text byte weights, indexed by high then low nibble.
struct Weights([[f64; 16]; 16]);

impl Weights {
    fn new() -> Self {
        let total = (0..=u8::MAX)
            .map(|byte| f64::from(literal_probe_frequency(byte)))
            .sum::<f64>();
        let mut weights = [[0.0; 16]; 16];
        for byte in 0..=u8::MAX {
            weights[usize::from(byte >> 4)][usize::from(byte & 0xf)] =
                f64::from(literal_probe_frequency(byte)) / total;
        }
        Self(weights)
    }

    /// The chance that a typical-text window passes a bucket's fingerprint.
    fn rate(&self, masks: &Masks, mask_len: usize) -> f64 {
        (0..mask_len)
            .map(|position| {
                let mut sum = 0.0;
                let mut high = masks.high[position];
                while high != 0 {
                    let row = &self.0[high.trailing_zeros() as usize];
                    high &= high - 1;
                    let mut low = masks.low[position];
                    while low != 0 {
                        sum += row[low.trailing_zeros() as usize];
                        low &= low - 1;
                    }
                }
                sum
            })
            .product()
    }
}

/// One bucket of the plan.
struct Bucket {
    members: Vec<usize>,
    capacity: usize,
    masks: Masks,
    rate: f64,
}

/// The order in which to hand distinct `prefixes` of one length to the packed
/// searcher, so that it groups similar prefixes into its buckets and passes
/// fewer false candidates on typical text.
///
/// The searcher assigns prefix `i` to bucket `buckets - 1 - i % buckets`,
/// unless an earlier prefix has the same low nibbles, whose bucket it joins.
/// Distinct equal-length prefixes match at most one per start, so their order
/// never changes which match the searcher reports.
pub(super) fn packed_bucket_order(prefixes: &[&[u8]]) -> Vec<usize> {
    let count = prefixes.len();
    let buckets = if count > 32 { 16 } else { 8 };
    let identity = (0..count).collect::<Vec<_>>();
    let Some(mask_len) = prefixes
        .first()
        .map(|prefix| prefix.len().min(MAX_MASK_LEN))
    else {
        return identity;
    };
    if count <= buckets || prefixes.iter().any(|prefix| prefix.len() < mask_len) {
        return identity;
    }
    let low_nibbles = |prefix: &[u8]| -> [u8; MAX_MASK_LEN] {
        let mut nibbles = [0; MAX_MASK_LEN];
        for (nibble, &byte) in nibbles.iter_mut().zip(&prefix[..mask_len]) {
            *nibble = byte & 0xf;
        }
        nibbles
    };
    // Prefixes sharing low nibbles always share a bucket, so plan them as one unit.
    let mut units = Vec::<Vec<usize>>::new();
    let mut unit_nibbles = Vec::<[u8; MAX_MASK_LEN]>::new();
    for (index, prefix) in prefixes.iter().enumerate() {
        let nibbles = low_nibbles(prefix);
        if let Some(unit) = unit_nibbles.iter().position(|&known| known == nibbles) {
            units[unit].push(index);
        } else {
            units.push(vec![index]);
            unit_nibbles.push(nibbles);
        }
    }
    let weights = Weights::new();
    let unit_masks = units
        .iter()
        .map(|unit| {
            let mut masks = Masks::default();
            for &index in unit {
                masks.add(prefixes[index], mask_len);
            }
            masks
        })
        .collect::<Vec<_>>();
    let merged = |left: &Masks, right: &Masks| {
        let mut masks = *left;
        for position in 0..mask_len {
            masks.low[position] |= right.low[position];
            masks.high[position] |= right.high[position];
        }
        masks
    };
    let mut plan = (0..buckets)
        .map(|bucket| Bucket {
            members: Vec::new(),
            capacity: (0..count)
                .filter(|index| buckets - 1 - index % buckets == bucket)
                .count(),
            masks: Masks::default(),
            rate: 0.0,
        })
        .collect::<Vec<_>>();
    // Place the most frequent units first, each where it adds the least rate.
    let mut order = (0..units.len()).collect::<Vec<_>>();
    let unit_rates = unit_masks
        .iter()
        .map(|masks| weights.rate(masks, mask_len))
        .collect::<Vec<_>>();
    order.sort_by(|&left, &right| unit_rates[right].total_cmp(&unit_rates[left]));
    for &unit in &order {
        let size = units[unit].len();
        let fits = plan
            .iter()
            .enumerate()
            .filter(|(_, bucket)| bucket.members.len() + size <= bucket.capacity)
            .map(|(index, bucket)| {
                let masks = merged(&bucket.masks, &unit_masks[unit]);
                (index, weights.rate(&masks, mask_len) - bucket.rate)
            })
            .min_by(|(_, left), (_, right)| left.total_cmp(right))
            .map(|(index, _)| index);
        let bucket = fits.unwrap_or_else(|| {
            (0..buckets)
                .max_by_key(|&index| {
                    plan[index]
                        .capacity
                        .saturating_sub(plan[index].members.len())
                })
                .unwrap_or(0)
        });
        let target = &mut plan[bucket];
        target.masks = merged(&target.masks, &unit_masks[unit]);
        target.rate = weights.rate(&target.masks, mask_len);
        target.members.push(unit);
    }
    improve_by_swaps(&mut plan, &units, &unit_masks, &weights, mask_len);
    realize(&plan, &units, buckets, count)
}

/// Swap equal-size units between buckets while that lowers the summed rate.
fn improve_by_swaps(
    plan: &mut [Bucket],
    units: &[Vec<usize>],
    unit_masks: &[Masks],
    weights: &Weights,
    mask_len: usize,
) {
    let masks_of = |members: &[usize]| {
        let mut masks = Masks::default();
        for &unit in members {
            for position in 0..mask_len {
                masks.low[position] |= unit_masks[unit].low[position];
                masks.high[position] |= unit_masks[unit].high[position];
            }
        }
        masks
    };
    for _ in 0..SWAP_PASSES {
        let mut improved = false;
        for left in 0..plan.len() {
            for right in left + 1..plan.len() {
                for left_slot in 0..plan[left].members.len() {
                    for right_slot in 0..plan[right].members.len() {
                        let left_unit = plan[left].members[left_slot];
                        let right_unit = plan[right].members[right_slot];
                        if units[left_unit].len() != units[right_unit].len() {
                            continue;
                        }
                        plan[left].members[left_slot] = right_unit;
                        plan[right].members[right_slot] = left_unit;
                        let left_masks = masks_of(&plan[left].members);
                        let right_masks = masks_of(&plan[right].members);
                        let left_rate = weights.rate(&left_masks, mask_len);
                        let right_rate = weights.rate(&right_masks, mask_len);
                        if left_rate + right_rate < (plan[left].rate + plan[right].rate) * 0.999 {
                            plan[left].masks = left_masks;
                            plan[left].rate = left_rate;
                            plan[right].masks = right_masks;
                            plan[right].rate = right_rate;
                            improved = true;
                        } else {
                            plan[left].members[left_slot] = left_unit;
                            plan[right].members[right_slot] = right_unit;
                        }
                    }
                }
            }
        }
        if !improved {
            break;
        }
    }
}

/// Lay the plan out so that position `i` falls in bucket `buckets - 1 - i % buckets`.
fn realize(plan: &[Bucket], units: &[Vec<usize>], buckets: usize, count: usize) -> Vec<usize> {
    let pending = plan
        .iter()
        .map(|bucket| {
            bucket
                .members
                .iter()
                .flat_map(|&unit| units[unit].iter().copied())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let mut next = vec![0; buckets];
    let mut order = Vec::with_capacity(count);
    for position in 0..count {
        let bucket = buckets - 1 - position % buckets;
        let source = if next[bucket] < pending[bucket].len() {
            bucket
        } else {
            (0..buckets)
                .find(|&other| next[other] < pending[other].len())
                .unwrap_or(bucket)
        };
        if let Some(&index) = pending[source].get(next[source]) {
            order.push(index);
            next[source] += 1;
        }
    }
    order
}
