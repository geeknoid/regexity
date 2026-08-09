//! Independent scalar oracle for consecutive byte-class candidate runs and SIMD minima.

use regexity::_private::RangeScanner;
use std::iter;

fn expected(
    ranges: &[(u8, u8)],
    include_high: bool,
    bytes: &[u8],
    from: usize,
    min: usize,
) -> Option<usize> {
    let remaining = bytes.get(from..)?;
    if min == 0 {
        return Some(from);
    }
    if min > remaining.len() {
        return None;
    }
    remaining
        .windows(min)
        .position(|window| {
            window.iter().all(|&byte| {
                (include_high && byte >= 128)
                    || ranges.iter().any(|&(lo, hi)| (lo..=hi).contains(&byte))
            })
        })
        .map(|offset| from + offset)
}

fn compare(ranges: &[(u8, u8)], include_high: bool, bytes: &[u8], offsets: &[usize]) {
    let scanner = RangeScanner::new(ranges, include_high);
    for min in (0..=40).chain([63, 64, 65, usize::MAX]) {
        for &from in offsets {
            assert_eq!(
                scanner.find_run(bytes, from, min),
                expected(ranges, include_high, bytes, from, min),
                "ranges={ranges:?}, high={include_high}, bytes={bytes:?}, from={from}, min={min}"
            );
        }
    }
}

#[test]
fn every_minimum_and_vector_lane_preserves_first_qualifying_run() {
    for start in 0..=65 {
        for min in 1usize..=40 {
            for len in [min - 1, min, min + 1, 65] {
                let mut bytes = vec![b'!'; start];
                bytes.extend(iter::repeat_n(b'a', len));
                bytes.extend_from_slice(b"!aa!aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa!");
                let scanner = RangeScanner::new(&[(b'a', b'z')], false);
                for from in [0, start.saturating_sub(1), start, start + 1, bytes.len()] {
                    assert_eq!(
                        scanner.find_run(&bytes, from, min),
                        expected(&[(b'a', b'z')], false, &bytes, from, min),
                        "start={start}, len={len}, from={from}, min={min}"
                    );
                }
            }
        }
    }
}

#[test]
fn run_masks_handle_full_empty_alternating_and_high_byte_membership() {
    for len in [0, 1, 15, 16, 31, 32, 33, 63, 64, 65, 95, 96, 129] {
        for unit in [
            b"a".as_slice(),
            b"!",
            b"a!",
            b"\xff",
            b"a\x80\xff!",
            b"az09_\xc3\xa9!",
        ] {
            let bytes = unit.iter().copied().cycle().take(len).collect::<Vec<_>>();
            let offsets = (0..=len + 1).chain([usize::MAX]).collect::<Vec<_>>();
            for (ranges, high) in [
                (&[(b'a', b'z')][..], false),
                (&[(b'a', b'z')][..], true),
                (&[(b'0', b'9'), (b'a', b'z'), (b'_', b'_')][..], false),
                (&[(128, 255)][..], false),
                (&[][..], false),
                (&[][..], true),
                (&[(0, 255)][..], false),
            ] {
                compare(ranges, high, &bytes, &offsets);
            }
        }
    }
}

#[test]
fn deterministic_mixed_byte_runs_agree_at_every_start_offset() {
    let ranges = [(b'0', b'9'), (b'A', b'Z'), (b'a', b'z')];
    let mut state = 0x1234_5678u32;
    for sample in 0..32 {
        let bytes = (0..sample * 5)
            .map(|_| {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                state.to_be_bytes()[0]
            })
            .collect::<Vec<_>>();
        let offsets = (0..=bytes.len() + 1).collect::<Vec<_>>();
        compare(&ranges, false, &bytes, &offsets);
        compare(&ranges, true, &bytes, &offsets);
    }
}
