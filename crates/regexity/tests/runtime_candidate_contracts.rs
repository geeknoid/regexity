#![allow(missing_docs, reason = "focused runtime candidate integration tests")]

// The public helper directly calls the private try_at_is_match kernel.
use regexity::helpers::{
    LiteralSet, ONEPASS_ABSENT as ABSENT, OnePassTables, onepass_is_match as try_at_is_match, scan_to,
};
use regexity::regex;

regex!(
    CompactContract,
    r"([ab]{20})(z?)\z",
    force_backend = OnePass
);

fn manual_tables() -> OnePassTables<'static> {
    OnePassTables {
        state_trans_off: &[0, 2, 2, 2, 2],
        trans_lo: b"ac",
        trans_hi: b"ac",
        trans_next: &[1, 2],
        trans_writes_off: &[0, 0],
        trans_writes_len: &[0, 0],
        state_accept_off: &[0, ABSENT, 0, ABSENT],
        state_accept_len: &[0; 4],
        state_eoi_off: &[ABSENT, 0, ABSENT, ABSENT],
        state_eoi_len: &[0; 4],
        writes: &[],
        starts: [0; 4],
        utf8: false,
    }
}

#[test]
fn onepass_transition_precedes_acceptance() {
    let tables = manual_tables();
    assert!(try_at_is_match(&tables, b"a", 0, b'\n'));
    assert!(!try_at_is_match(&tables, b"aa", 0, b'\n'));
    assert!(!try_at_is_match(&tables, b"c", 0, b'\n'));
    assert!(try_at_is_match(&tables, b"cx", 0, b'\n'));
    assert!(try_at_is_match(&tables, b"x", 0, b'\n'));
}

#[test]
fn onepass_first_overlapping_transition_wins() {
    // Compiler output is disjoint; this separately guards first-hit behavior
    // for manually supplied, fully bounded overlapping rows.
    let tables = OnePassTables {
        trans_lo: b"aa",
        trans_hi: b"zz",
        trans_next: &[3, 1],
        ..manual_tables()
    };
    assert!(!try_at_is_match(&tables, b"a", 0, b'\n'));
    let reversed = OnePassTables {
        trans_next: &[1, 3],
        ..tables
    };
    assert!(try_at_is_match(&reversed, b"a", 0, b'\n'));
}

#[test]
fn onepass_context_selects_start_and_custom_terminator() {
    let tables = OnePassTables {
        state_trans_off: &[0; 5],
        trans_lo: &[],
        trans_hi: &[],
        trans_next: &[],
        trans_writes_off: &[],
        trans_writes_len: &[],
        starts: [0, 1, 2, 3],
        state_eoi_off: &[0, ABSENT, 0, ABSENT],
        ..manual_tables()
    };
    assert!(try_at_is_match(&tables, b"", 0, b'\n'));
    for (prefix, expected) in [
        (b'A', false),
        (b'7', false),
        (b'_', false),
        (b'\n', true),
        (b'!', false),
        (0xFF, false),
    ] {
        assert_eq!(
            try_at_is_match(&tables, &[prefix], 1, b'\n'),
            expected,
            "prefix={prefix}"
        );
        assert_eq!(
            try_at_is_match(&tables, &[prefix, b'x'], 1, b'\n'),
            expected,
            "prefix={prefix} with right context"
        );
    }
    assert!(try_at_is_match(&tables, b"_", 1, b'_'));
    assert!(!try_at_is_match(&tables, b"\n", 1, b'_'));
}

#[test]
fn onepass_eoi_is_not_byte_fallback() {
    let tables = manual_tables();
    assert!(!try_at_is_match(&tables, b"", 0, b'\n'));
    assert!(try_at_is_match(&tables, b"x", 0, b'\n'));
    assert!(try_at_is_match(&tables, b"a", 0, b'\n'));
    assert!(!try_at_is_match(&tables, b"ax", 0, b'\n'));
    assert!(!try_at_is_match(&tables, b"c", 0, b'\n'));
    assert!(try_at_is_match(&tables, b"cx", 0, b'\n'));
}

fn bounded_control(bytes: &[u8], at: usize) -> bool {
    let Some((&first, rest)) = bytes.get(at..).and_then(|tail| tail.split_first()) else {
        return false;
    };
    match first {
        b'a' => rest.is_empty(),
        b'c' => !rest.is_empty(),
        _ => true,
    }
}

#[test]
fn onepass_offsets_and_bounded_control() {
    let tables = manual_tables();
    let alphabet = [b'a', b'c', b'x', 0, 0xFF];
    for len in 0..=3 {
        for mut code in 0..alphabet.len().pow(len) {
            let mut bytes = Vec::new();
            for _ in 0..len {
                bytes.push(alphabet[code % alphabet.len()]);
                code /= alphabet.len();
            }
            for at in (0..=bytes.len() + 1).chain([usize::MAX]) {
                assert_eq!(
                    try_at_is_match(&tables, &bytes, at, b'\n'),
                    bounded_control(&bytes, at),
                    "bytes={bytes:?}, at={at}"
                );
            }
        }
    }
    // Invalid offsets must be rejected before accessing any table or context.
    let inaccessible = OnePassTables {
        state_trans_off: &[],
        starts: [u32::MAX; 4],
        ..tables
    };
    assert!(!try_at_is_match(&inaccessible, b"", 1, b'\n'));
    assert!(!try_at_is_match(&inaccessible, b"x", usize::MAX, b'\n'));
}

#[test]
fn onepass_generated_tables_match_anchored_oracle() {
    // Access actual emitted tables, bypassing public-operation portfolios and
    // the direct-walk lowering so this exercises the candidate itself.
    let tables = __regexity_compactcontract::tables();
    let oracle = regex::bytes::Regex::new(r"\A([ab]{20})(z?)\z")
        .expect("fixed ASCII oracle pattern");
    let mut haystacks = vec![
        Vec::new(),
        vec![b'a'; 19],
        vec![b'a'; 20],
        vec![b'a'; 21],
        vec![b'b'; 20],
        b"ababababababababababz".to_vec(),
        b"xababababababababababz".to_vec(),
        b"ababababababababababzz".to_vec(),
        b"abababababababababab\n".to_vec(),
    ];
    let mut non_ascii = vec![b'a'; 20];
    non_ascii[10] = 0xFF;
    haystacks.push(non_ascii);
    for bytes in haystacks {
        for at in (0..=bytes.len() + 1).chain([usize::MAX]) {
            let expected = bytes.get(at..).is_some_and(|tail| oracle.is_match(tail));
            assert_eq!(
                try_at_is_match(&tables, &bytes, at, b'\n'),
                expected,
                "bytes={bytes:?}, at={at}"
            );
        }
    }
}

#[test]
fn scan_to_stop_sets_and_offsets_match_scalar_search() {
    for stops in [
        &b""[..],
        &b"a"[..],
        &b"ab"[..],
        &b"abc"[..],
        &b"abcd"[..],
        &b"aaaa"[..],
        &[0, 0xFF][..],
    ] {
        for bytes in [
            &b""[..],
            &b"a"[..],
            &b"xxxxx"[..],
            &b"dxcxbxa"[..],
            &b"aabcd"[..],
            &[0xFF, b'x', 0][..],
        ] {
            for from in (0..=bytes.len() + 1).chain([usize::MAX]) {
                let expected = bytes
                    .iter()
                    .enumerate()
                    .find(|(at, byte)| *at >= from && stops.contains(byte))
                    .map_or(bytes.len(), |(at, _)| at);
                assert_eq!(
                    scan_to(bytes, from, stops),
                    expected,
                    "bytes={bytes:?}, stops={stops:?}, from={from}"
                );
            }
        }
    }
}

fn decimal_set() -> LiteralSet {
    let patterns: Vec<String> = (0..32).rev().map(|value| format!("item{value:03}x")).collect();
    let refs: Vec<&str> = patterns.iter().map(String::as_str).collect();
    LiteralSet::new(&refs, false)
}

#[test]
fn decimal_truncated_fixed_width_prefixes() {
    let set = decimal_set();
    for bytes in [
        &b""[..],
        &b"item"[..],
        &b"item0"[..],
        &b"item00"[..],
        &b"item000"[..],
        &b"itemitem"[..],
        &b"item0item"[..],
        &b"xxitem00"[..],
    ] {
        for from in (0..=bytes.len() + 1).chain([usize::MAX]) {
            assert_eq!(set.find_pattern(bytes, from), None, "{bytes:?} from={from}");
            assert_eq!(set.find(bytes, from), None, "{bytes:?} from={from}");
        }
        assert_eq!(set.count(bytes), 0, "{bytes:?}");
    }
    for cut in 0..8 {
        let mut bytes = b"item031x--".to_vec();
        bytes.extend_from_slice(&b"item000x"[..cut]);
        assert_eq!(set.find_pattern(&bytes, 0), Some((0, 8, 0)));
        assert_eq!(set.find_pattern(&bytes, 8), None);
        assert_eq!(set.count(&bytes), 1, "cut={cut}");
    }
}

#[test]
fn decimal_rejections_preserve_later_valid_matches() {
    let set = decimal_set();
    for rejected in [
        "item999x",
        "item032x",
        "item-01x",
        "item0a1x",
        "item001y",
        "itemitem",
    ] {
        let bytes = format!("{rejected}item001xitem000x");
        let start = rejected.len();
        assert_eq!(
            set.find_pattern(bytes.as_bytes(), 0),
            Some((start, start + 8, 30)),
            "{rejected}"
        );
        assert_eq!(
            set.find_pattern(bytes.as_bytes(), start + 1),
            Some((start + 8, start + 16, 31)),
            "{rejected}"
        );
        assert_eq!(set.count(bytes.as_bytes()), 2, "{rejected}");
    }
}
