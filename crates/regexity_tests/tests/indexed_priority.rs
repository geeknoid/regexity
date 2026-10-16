//! Direct span witnesses for indexed byte-split priority and deduplication.

use regexity::helpers::{
    PIKE_BYTE, PIKE_BYTE_SPLIT, PIKE_MATCH, PIKE_SPLIT, PikeTables, pike_find_span_indexed,
};

#[test]
fn indexed_buckets_preserve_different_length_priority_with_shared_duplicate_targets() {
    let tags = [
        PIKE_SPLIT,
        PIKE_BYTE_SPLIT,
        PIKE_BYTE,
        PIKE_BYTE,
        PIKE_SPLIT,
        PIKE_BYTE,
        PIKE_MATCH,
    ];
    // State 2 starts "ab", state 3 starts "a"; both also occur in an ordinary
    // split. Repeating a bucket target must not change the winning continuation.
    for (outer, bucket, pattern) in [
        (&[1, 4][..], &[2, 3, 2][..], "ab|a|a|ab"),
        (&[4, 1][..], &[2, 3, 2][..], "a|ab|ab|a"),
        (&[1, 4][..], &[3, 2, 3][..], "a|ab|a|ab"),
        (&[6, 1, 4][..], &[2, 3, 2][..], "|ab|a|a|ab"),
        (&[1, 6, 4][..], &[2, 3, 2][..], "ab|a||a|ab"),
    ] {
        let mut splits = outer.to_vec();
        let ordinary_offset = u32::try_from(splits.len()).expect("small target list");
        splits.extend([3, 2]);
        let bucket_offset = splits.len();
        splits.resize(bucket_offset + 257, 0);
        for byte in 0..=255u8 {
            splits[bucket_offset + usize::from(byte)] =
                u32::try_from(splits.len()).expect("small bucket table");
            if byte == b'a' {
                splits.extend_from_slice(bucket);
            }
        }
        splits[bucket_offset + 256] = u32::try_from(splits.len()).expect("small bucket table");
        let arg_a = [
            0,
            u32::try_from(bucket_offset).expect("small bucket offset"),
            u32::from(b'a'),
            u32::from(b'a'),
            ordinary_offset,
            u32::from(b'b'),
            0,
        ];
        let arg_b = [
            u32::try_from(outer.len()).expect("small outer split"),
            0,
            u32::from(b'a'),
            u32::from(b'a'),
            2,
            u32::from(b'b'),
            0,
        ];
        let program = PikeTables {
            tags: &tags,
            arg_a: &arg_a,
            arg_b: &arg_b,
            arg_c: &[0, 0, 5, 6, 0, 6, 0],
            splits: &splits,
            start: 0,
            terminator: b'\n',
            utf8: true,
        };
        let reference = regex::Regex::new(pattern).expect("literal alternation oracle");
        for input in [
            "",
            "a",
            "ab",
            "aba",
            "aab",
            "ba",
            "b",
            "\u{e9}ab",
            "\u{1f980}aba",
        ] {
            for start in input
                .char_indices()
                .map(|(index, _)| index)
                .chain(core::iter::once(input.len()))
            {
                assert_eq!(
                    pike_find_span_indexed(&program, input.as_bytes(), start),
                    reference
                        .find_at(input, start)
                        .map(|m| (m.start(), m.end())),
                    "pattern {pattern:?} on {input:?} from {start}"
                );
            }
        }
    }
}
