//! Held-out byte-class run contracts, independent of scanner implementation.

use regexity::_private::RangeScanner;

fn member(byte: u8, ranges: &[(u8, u8)], high: bool) -> bool {
    (high && byte >= 128) || ranges.iter().any(|&(lo, hi)| (lo..=hi).contains(&byte))
}

fn oracle(
    bytes: &[u8],
    ranges: &[(u8, u8)],
    high: bool,
    from: usize,
    minimum: usize,
) -> Option<usize> {
    let tail = bytes.get(from..)?;
    if minimum == 0 {
        return Some(from);
    }
    tail.windows(minimum)
        .position(|window| window.iter().all(|&byte| member(byte, ranges, high)))
        .map(|offset| from + offset)
}

fn check(bytes: &[u8], ranges: &[(u8, u8)], high: bool) {
    let scanner = RangeScanner::new(ranges, high);
    for minimum in (1..=33).chain([47, 63, 64, 65, 96]) {
        let count = bytes
            .split(|&byte| !member(byte, ranges, high))
            .filter(|run| run.len() >= minimum)
            .count();
        assert_eq!(
            scanner.count_runs(bytes, minimum),
            count,
            "Count len={}, ranges={ranges:?}, high={high}, minimum={minimum}",
            bytes.len()
        );
        for from in [
            0,
            1,
            15,
            16,
            17,
            30,
            31,
            32,
            33,
            62,
            63,
            64,
            65,
            bytes.len(),
        ] {
            assert_eq!(
                scanner.find_run(bytes, from, minimum),
                oracle(bytes, ranges, high, from, minimum),
                "Find len={}, ranges={ranges:?}, high={high}, minimum={minimum}, from={from}",
                bytes.len()
            );
        }
    }
}

#[test]
fn every_minimum_preserves_runs_split_across_disjoint_blocks() {
    for start in 0..=65 {
        for length in [1, 2, 15, 16, 17, 30, 31, 32, 33, 47, 63, 64, 65, 96] {
            let mut bytes = vec![b'!'; start];
            bytes.extend(vec![b'a'; length]);
            bytes.extend(b"!aa!aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa!");
            check(&bytes, &[(b'a', b'a')], false);
        }
    }
}

#[test]
fn dense_sparse_empty_and_end_tails_cover_range_and_nibble_classifiers() {
    for length in [0, 1, 15, 16, 17, 31, 32, 33, 63, 64, 65, 127, 128, 129] {
        for ranges in [
            &[(b'a', b'z')][..],
            &[(b'0', b'9'), (b'A', b'F')][..],
            &[(b'q', b'q'), (b'x', b'x'), (b'z', b'z')][..],
            &[(0, b'!'), (b'#', 127)][..],
        ] {
            for byte in [b'!', b'"', b'A', b'q', 0, 127, 128, 255] {
                check(&vec![byte; length], ranges, false);
            }
            let bytes: Vec<_> = (0..length).map(|index| b"!qAxz0\"!"[index % 8]).collect();
            check(&bytes, ranges, false);
        }
    }
}

#[test]
fn arbitrary_byte_ranges_and_high_policy_preserve_membership() {
    let bytes: Vec<_> = (0..=255u8)
        .chain((0..=255u8).rev())
        .cycle()
        .take(1025)
        .collect();
    for ranges in [
        &[][..],
        &[(0, 255)][..],
        &[(120, 143)][..],
        &[(128, 159), (192, 223), (240, 255)][..],
        &[(0, 0), (b'a', b'z'), (254, 255)][..],
    ] {
        check(&bytes, ranges, false);
        check(&bytes, ranges, true);
    }
}

#[test]
fn separated_short_runs_never_combine_to_meet_a_minimum() {
    for minimum in 2..=65 {
        let mut bytes = Vec::new();
        for _ in 0..5 {
            bytes.extend(vec![b'x'; minimum - 1]);
            bytes.push(b'!');
        }
        let scanner = RangeScanner::new(&[(b'x', b'x')], false);
        assert_eq!(scanner.find_run(&bytes, 0, minimum), None);
        assert_eq!(scanner.count_runs(&bytes, minimum), 0);
        let expected = bytes.len();
        bytes.extend(vec![b'x'; minimum]);
        assert_eq!(scanner.find_run(&bytes, 0, minimum), Some(expected));
        assert_eq!(scanner.count_runs(&bytes, minimum), 1);
    }
}

#[test]
fn zero_minimum_and_past_end_find_offsets_follow_slice_contract() {
    let scanner = RangeScanner::new(&[(b'a', b'z')], false);
    for bytes in [&b""[..], &b"abc!abc"[..], &[0, 128, 255][..]] {
        for from in 0..=bytes.len() {
            assert_eq!(scanner.find_run(bytes, from, 0), Some(from));
        }
        for from in [bytes.len() + 1, usize::MAX] {
            for minimum in [0, 1, 32, 33, usize::MAX] {
                assert_eq!(scanner.find_run(bytes, from, minimum), None);
            }
        }
        assert_eq!(scanner.find_run(bytes, 0, usize::MAX), None);
    }
}
