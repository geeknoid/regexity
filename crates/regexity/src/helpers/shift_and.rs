//! Bit-parallel Shift-And scanning for the literal-poor components of a
//! `RegexSet`.
//!
//! A `RegexSet` normally compiles to one independent matcher per pattern. That
//! is a large win whenever a shared literal prefilter resolves the set, but a
//! set of *k* patterns with no usable literal has to scan the haystack *k*
//! times, and that is the case a set used as a router or a filter runs most
//! often.
//!
//! For components that are a plain sequence of ASCII character classes -- no
//! alternation, no unbounded repetition, no assertions -- the whole set can be
//! answered in one pass by the classic Shift-And simulation of Navarro and
//! Raffinot. Each class becomes one bit position; `B[c]` is the set of positions
//! whose class contains byte `c`; and
//!
//! ```text
//! D = ((D << 1) | INIT) & B[c]
//! ```
//!
//! advances every position of every pattern at once. `INIT` carries a one at the
//! first position of each packed pattern, which is also what makes the packing
//! safe: the only bit `D << 1` can push across a pattern boundary lands on the
//! next pattern's first position, and `INIT` sets that bit unconditionally
//! anyway, so the spurious carry changes nothing.
//!
//! This is not a runtime engine. `B` is a `const` computed by the proc macro;
//! what is here is four instructions per byte.
//!
//! **Two ways to step.** [`shift_and_any`] and [`shift_and_matches`] step one
//! byte at a time, which is only equivalent to stepping one character at a time
//! when every packed class is confined to ASCII. Given that, a byte at or above
//! `0x80` has an all-zero `B` entry, clears `D`, and can never be part of a
//! match -- which is exactly right, and it also means a reported match can never
//! start or end inside a UTF-8 sequence.
//!
//! When a packing contains a class that does reach past ASCII -- Unicode `\d`,
//! `\s`, or any negated class -- the proc macro emits a `fn(char) -> u64` for
//! the non-ASCII half and calls [`shift_and_any_utf8`] or
//! [`shift_and_matches_utf8`], which decode the haystack and advance `D` once
//! per character. Which pair is used is fixed at build time;
//! `regexity_macros_impl` decides, and nothing here can check it.

use core::array;
use core::str::Chars;

/// Whether any packed pattern in `ends` matches somewhere in `bytes`.
///
/// Stops within a chunk of the first match, so a matching haystack costs only as
/// much as its prefix. `ends` is the union of every packed pattern's
/// final-position bit.
///
/// The match test is hoisted out of the byte loop, but do not expect much from
/// that: measured against the same loop with a per-byte branch it was worth
/// about 4% (117 us to 112 us on the `literal-poor` set). `D` is a serial
/// dependency chain of three operations, so the loop is latency-bound on `D`
/// rather than on the test, and the branch predicts perfectly in the common
/// no-match case. The chunked form is kept because it is at worst neutral and
/// because the answer -- "does any pattern match anywhere" -- genuinely does not
/// care where in the chunk it happened.
#[must_use]
pub fn shift_and_any(bytes: &[u8], b: &[u64; 256], init: u64, ends: u64) -> bool {
    if bytes.len() < PARALLEL_MIN {
        let mut d: u64 = 0;
        for chunk in bytes.chunks(CHUNK) {
            let mut seen: u64 = 0;
            for &c in chunk {
                d = ((d << 1) | init) & b[c as usize];
                seen |= d;
            }

            if seen & ends != 0 {
                return true;
            }
        }
        return false;
    }

    let seg = bytes.len() / LANES;
    let mut d = [0u64; LANES];
    let mut j = 0usize;
    while j < seg {
        let stop = (j + CHUNK).min(seg);
        let mut seen: u64 = 0;
        while j < stop {
            for (l, dl) in d.iter_mut().enumerate() {
                *dl = ((*dl << 1) | init) & b[bytes[l * seg + j] as usize];
                seen |= *dl;
            }
            j += 1;
        }
        if seen & ends != 0 {
            return true;
        }
    }
    for (l, mut dl) in d.into_iter().enumerate() {
        let start = (l + 1) * seg;
        let end = (start + OVERLAP).min(bytes.len());
        for &c in &bytes[start..end] {
            dl = ((dl << 1) | init) & b[c as usize];
            if dl & ends != 0 {
                return true;
            }
        }
    }
    false
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
/// Find the next match of one fixed-width packed byte pattern.
#[must_use]
#[inline(always)]
pub fn shift_and_find(
    bytes: &[u8],
    from: usize,
    b: &[u64; 256],
    init: u64,
    end: u64,
    width: usize,
) -> Option<(usize, usize)> {
    let mut d = 0u64;
    for (offset, &byte) in bytes.get(from..)?.iter().enumerate() {
        d = ((d << 1) | init) & b[byte as usize];
        if d & end != 0 {
            let match_end = from + offset + 1;
            return Some((match_end - width, match_end));
        }
    }
    None
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
/// Find a fixed-width packed pattern by scanning its first-position byte set.
#[must_use]
#[inline(always)]
pub fn shift_and_find_prefiltered<const N: usize>(
    bytes: &[u8],
    from: usize,
    b: &[u64; 256],
    init: u64,
    end: u64,
    width: usize,
    first: &[u8; N],
) -> Option<(usize, usize)> {
    let mut search = from;
    while let Some(start) = super::find_byte_set(bytes, search, first) {
        let match_end = start.checked_add(width)?;
        let candidate = bytes.get(start..match_end)?;
        let mut d = 0u64;
        for &byte in candidate {
            d = ((d << 1) | init) & b[byte as usize];
        }
        if d & end != 0 {
            return Some((start, match_end));
        }
        search = start + 1;
    }
    None
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
/// Find a fixed-width packed pattern occupying an entire line.
#[must_use]
#[inline(always)]
pub fn shift_and_find_line(
    bytes: &[u8],
    from: usize,
    b: &[u64; 256],
    init: u64,
    end: u64,
    width: usize,
    terminator: u8,
) -> Option<(usize, usize)> {
    if from > bytes.len() {
        return None;
    }
    let mut line = if from == 0 {
        0
    } else {
        let previous_end = super::scan_to(bytes, from - 1, &[terminator]);
        if previous_end == bytes.len() {
            return None;
        }
        previous_end + 1
    };
    loop {
        let match_end = line.checked_add(width)?;
        if match_end > bytes.len() {
            return None;
        }
        let mut d = 0u64;
        for &byte in &bytes[line..match_end] {
            d = ((d << 1) | init) & b[byte as usize];
        }
        if d & end != 0 && (match_end == bytes.len() || bytes[match_end] == terminator) {
            return Some((line, match_end));
        }
        let line_end = super::scan_to(bytes, line, &[terminator]);
        if line_end == bytes.len() {
            return None;
        }
        line = line_end + 1;
    }
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
/// Find the next line that a packed ASCII body cannot reject.
#[must_use]
#[inline(always)]
pub fn shift_and_next_line(
    bytes: &[u8],
    from: usize,
    b: &[u64; 256],
    init: u64,
    end: u64,
    width: usize,
    terminator: u8,
) -> Option<usize> {
    if from > bytes.len() {
        return None;
    }
    let mut line = if from == 0 {
        0
    } else {
        let previous_end = super::scan_to(bytes, from - 1, &[terminator]);
        if previous_end == bytes.len() {
            return None;
        }
        previous_end + 1
    };
    loop {
        let line_end = super::scan_to(bytes, line, &[terminator]);
        let body = &bytes[line..line_end];
        if !body.is_ascii() {
            return Some(line);
        }
        if body.len() == width {
            let mut d = 0u64;
            for &byte in body {
                d = ((d << 1) | init) & b[byte as usize];
            }
            if d & end != 0 {
                return Some(line);
            }
        }
        if line_end == bytes.len() {
            return None;
        }
        line = line_end + 1;
    }
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
/// Count non-overlapping whole-line matches of one packed pattern.
#[must_use]
#[inline(always)]
pub fn shift_and_count_lines(
    bytes: &[u8],
    b: &[u64; 256],
    init: u64,
    end: u64,
    width: usize,
    terminator: u8,
) -> usize {
    let mut count = 0;
    let mut from = 0;
    while let Some((_, match_end)) =
        shift_and_find_line(bytes, from, b, init, end, width, terminator)
    {
        count += 1;
        from = match_end;
    }
    count
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
/// Count non-overlapping matches of one fixed-width packed byte pattern.
#[must_use]
#[inline(always)]
pub fn shift_and_count(bytes: &[u8], b: &[u64; 256], init: u64, end: u64) -> usize {
    let mut count = 0;
    let mut d = 0u64;
    for &byte in bytes {
        d = ((d << 1) | init) & b[byte as usize];
        if d & end != 0 {
            count += 1;
            d = 0;
        }
    }
    count
}

/// Bytes a lane must run past the end of its own segment.
///
/// A packing holds at most 64 positions, so a match starting at the last byte of
/// a segment ends at most 63 bytes later. Running each lane that far past its
/// segment is what makes the union of the lanes equal to a single serial pass.
const OVERLAP: usize = 63;

/// Independent `D` chains run in one interleaved loop.
///
/// Four is the width at which the chains stop being latency-bound without
/// running out of registers or making the tail work (`LANES - 1` lanes times
/// [`OVERLAP`] bytes) noticeable.
const LANES: usize = 4;

/// Haystacks below this stay on the serial loop.
///
/// The interleaved form pays `(LANES - 1) * OVERLAP` bytes of redundant work and
/// only starts to win once the chains are long enough to hide the dependency.
const PARALLEL_MIN: usize = 4096;

/// Which packed patterns match somewhere in `bytes`, as a mask of final-position
/// bits.
///
/// The caller tests the result against each pattern's own end bit. Scanning stops
/// once every packed pattern has been seen, since nothing later can change the
/// answer.
#[must_use]
pub fn shift_and_matches(bytes: &[u8], b: &[u64; 256], init: u64, ends: u64) -> u64 {
    let mut hit: u64 = 0;
    if bytes.len() < PARALLEL_MIN {
        let mut d: u64 = 0;
        for chunk in bytes.chunks(CHUNK) {
            let mut seen: u64 = 0;
            for &c in chunk {
                d = ((d << 1) | init) & b[c as usize];
                seen |= d;
            }
            hit |= seen & ends;
            if hit == ends {
                break;
            }
        }
        return hit;
    }

    let seg = bytes.len() / LANES;
    let mut d = [0u64; LANES];
    let mut j = 0usize;
    while j < seg {
        let stop = (j + CHUNK).min(seg);
        let mut seen: u64 = 0;
        while j < stop {
            for (l, dl) in d.iter_mut().enumerate() {
                *dl = ((*dl << 1) | init) & b[bytes[l * seg + j] as usize];
                seen |= *dl;
            }
            j += 1;
        }
        hit |= seen & ends;
        if hit == ends {
            return hit;
        }
    }
    for (l, mut dl) in d.into_iter().enumerate() {
        let start = (l + 1) * seg;
        let end = (start + OVERLAP).min(bytes.len());
        for &c in &bytes[start..end] {
            dl = ((dl << 1) | init) & b[c as usize];
            hit |= dl & ends;
        }
    }
    hit
}

/// Units between match tests. Large enough that the test is noise, small enough
/// that a match near the start of a large haystack still exits early.
const CHUNK: usize = 256;

/// Whether any packed pattern in `ends` matches somewhere in `s`, stepping one
/// character at a time.
///
/// The character-stepped form of [`shift_and_any`], for a packing that contains
/// at least one position reaching past ASCII. `b` still answers the 128 ASCII
/// characters as a table lookup; `wide` is the generated membership function for
/// everything above, returning the positions whose class contains `c`. Positions
/// confined to ASCII contribute nothing to its result, which is what keeps the
/// two halves consistent.
///
/// Stepping characters rather than bytes is what makes a class like Unicode
/// `\d` exact: one position advances once per character however many bytes the
/// character occupies. An all-ASCII haystack pays one predictable compare per
/// byte for the privilege, which the serial dependency chain on `D` largely
/// hides.
#[must_use]
pub fn shift_and_any_utf8(
    s: &str,
    b: &[u64; 256],
    init: u64,
    ends: u64,
    wide: fn(char) -> u64,
) -> bool {
    if s.len() < PARALLEL_MIN {
        let mut d: u64 = 0;
        let mut seen: u64 = 0;
        let mut since_test = 0usize;
        for c in s.chars() {
            let mask = if c.is_ascii() { b[c as usize] } else { wide(c) };
            d = ((d << 1) | init) & mask;
            seen |= d;
            since_test += 1;
            if since_test == CHUNK {
                if seen & ends != 0 {
                    return true;
                }
                seen = 0;
                since_test = 0;
            }
        }
        return seen & ends != 0;
    }

    let mut lanes = lanes(s);
    let mut d = [0u64; LANES];
    let mut seen: u64 = 0;
    let mut since_test = 0usize;
    'outer: loop {
        for l in 0..LANES {
            let Some(c) = lanes[l].next() else {
                break 'outer;
            };
            let mask = if c.is_ascii() { b[c as usize] } else { wide(c) };
            d[l] = ((d[l] << 1) | init) & mask;
            seen |= d[l];
        }
        since_test += 1;
        if since_test == CHUNK {
            if seen & ends != 0 {
                return true;
            }
            seen = 0;
            since_test = 0;
        }
    }
    for l in 0..LANES {
        let mut dl = d[l];
        for c in lanes[l].by_ref() {
            let mask = if c.is_ascii() { b[c as usize] } else { wide(c) };
            dl = ((dl << 1) | init) & mask;
            seen |= dl;
        }
    }
    seen & ends != 0
}

/// The `LANES` overlapping character iterators one call is split into.
///
/// Lane `l` owns the match *starts* in its own segment and runs [`OVERLAP`]
/// characters past the end of it, which is as far as a match starting on its
/// last character can reach. Every start in `s` is in exactly one lane's
/// segment, so the union of the lanes is a single serial pass.
///
/// Segment boundaries are rounded down to character boundaries, since a lane
/// starting mid-sequence would decode nonsense.
fn lanes(s: &str) -> [Chars<'_>; LANES] {
    let seg = s.len() / LANES;
    let begin = array::from_fn::<usize, LANES, _>(|l| {
        let mut i = l * seg;
        while !s.is_char_boundary(i) {
            i -= 1;
        }
        i
    });
    array::from_fn(|l| {
        let end = if l + 1 == LANES {
            s.len()
        } else {
            let mut it = s[begin[l + 1]..].char_indices();
            it.nth(OVERLAP)
                .map_or(s.len(), |(off, _)| begin[l + 1] + off)
        };
        s[begin[l]..end].chars()
    })
}

/// Which packed patterns match somewhere in `s`, stepping one character at a
/// time.
///
/// The character-stepped form of [`shift_and_matches`]; see
/// [`shift_and_any_utf8`] for what `wide` is.
#[must_use]
pub fn shift_and_matches_utf8(
    s: &str,
    b: &[u64; 256],
    init: u64,
    ends: u64,
    wide: fn(char) -> u64,
) -> u64 {
    let mut hit: u64 = 0;
    if s.len() < PARALLEL_MIN {
        let mut d: u64 = 0;
        let mut seen: u64 = 0;
        let mut since_test = 0usize;
        for c in s.chars() {
            let mask = if c.is_ascii() { b[c as usize] } else { wide(c) };
            d = ((d << 1) | init) & mask;
            seen |= d;
            since_test += 1;
            if since_test == CHUNK {
                hit |= seen & ends;
                if hit == ends {
                    return hit;
                }
                seen = 0;
                since_test = 0;
            }
        }
        return hit | (seen & ends);
    }

    let mut lanes = lanes(s);
    let mut d = [0u64; LANES];
    let mut seen: u64 = 0;
    let mut since_test = 0usize;
    'outer: loop {
        for l in 0..LANES {
            let Some(c) = lanes[l].next() else {
                break 'outer;
            };
            let mask = if c.is_ascii() { b[c as usize] } else { wide(c) };
            d[l] = ((d[l] << 1) | init) & mask;
            seen |= d[l];
        }
        since_test += 1;
        if since_test == CHUNK {
            hit |= seen & ends;
            if hit == ends {
                return hit;
            }
            seen = 0;
            since_test = 0;
        }
    }
    for l in 0..LANES {
        let mut dl = d[l];
        for c in lanes[l].by_ref() {
            let mask = if c.is_ascii() { b[c as usize] } else { wide(c) };
            dl = ((dl << 1) | init) & mask;
            seen |= dl;
        }
    }
    hit | (seen & ends)
}

#[cfg(test)]
mod tests {
    use std::iter;

    use super::*;

    /// A per-position byte predicate, as the proc macro would emit one.
    type Class = fn(u8) -> bool;

    /// Build the table for a sequence of packed patterns, each given as a list
    /// of per-position byte predicates.
    fn table(patterns: &[&[Class]]) -> ([u64; 256], u64, u64) {
        let mut b = [0u64; 256];
        let (mut init, mut ends, mut bit) = (0u64, 0u64, 0u32);
        for pat in patterns {
            init |= 1 << bit;
            for &f in *pat {
                for c in 0..=255u8 {
                    if f(c) {
                        b[c as usize] |= 1 << bit;
                    }
                }
                bit += 1;
            }
            ends |= 1 << (bit - 1);
        }
        (b, init, ends)
    }

    fn digit(c: u8) -> bool {
        c.is_ascii_digit()
    }
    fn upper(c: u8) -> bool {
        c.is_ascii_uppercase()
    }

    #[test]
    fn finds_a_single_packed_pattern() {
        let (b, init, ends) = table(&[&[digit, digit, digit]]);
        assert!(shift_and_any(b"xx123xx", &b, init, ends));
        assert!(!shift_and_any(b"xx12xx", &b, init, ends));
        assert_eq!(shift_and_matches(b"xx123xx", &b, init, ends), ends);
        assert_eq!(shift_and_matches(b"xx12xx", &b, init, ends), 0);
    }

    #[test]
    fn prefiltered_find_checks_each_complete_candidate_from_the_requested_offset() {
        let (b, init, end) = table(&[&[upper, digit]]);
        let end = end & !init;
        let first = [b'A', b'B', b'C'];
        assert_eq!(
            shift_and_find_prefiltered(b"A1 x B! B2", 0, &b, init, end, 2, &first),
            Some((0, 2))
        );
        assert_eq!(
            shift_and_find_prefiltered(b"A1 x B! B2", 2, &b, init, end, 2, &first),
            Some((8, 10))
        );
        assert_eq!(
            shift_and_find_prefiltered(b"A!A2", 0, &b, init, end, 2, &first),
            Some((2, 4))
        );
        assert_eq!(
            shift_and_find_prefiltered(b"xxA", 0, &b, init, end, 2, &first),
            None
        );
        assert_eq!(
            shift_and_find_prefiltered(b"A1", 3, &b, init, end, 2, &first),
            None
        );
    }

    #[test]
    fn whole_line_search_honors_anchors_and_offsets() {
        let (b, init, end) = table(&[&[upper, digit]]);
        let end = end & !init;
        let haystack = b"A1\nxA1\nB2\nC3x\nD4";
        assert_eq!(
            shift_and_find_line(haystack, 0, &b, init, end, 2, b'\n'),
            Some((0, 2))
        );
        assert_eq!(
            shift_and_find_line(haystack, 2, &b, init, end, 2, b'\n'),
            Some((7, 9))
        );
        assert_eq!(shift_and_count_lines(haystack, &b, init, end, 2, b'\n'), 3);
    }

    #[test]
    fn line_prefilter_falls_back_for_non_ascii() {
        let (b, init, end) = table(&[&[upper, digit]]);
        let end = end & !init;
        assert_eq!(
            shift_and_next_line("bad\nЖ1\nA2".as_bytes(), 0, &b, init, end, 2, b'\n'),
            Some(4)
        );
        assert_eq!(
            shift_and_next_line(b"bad\nA2", 0, &b, init, end, 2, b'\n'),
            Some(4)
        );
        assert_eq!(
            shift_and_next_line(b"bad\nA!", 0, &b, init, end, 2, b'\n'),
            None
        );
    }

    #[test]
    fn packed_patterns_do_not_leak_into_each_other() {
        // Three digits packed before two uppercase. If the `<< 1` carry were not
        // covered by `INIT`, "12A" would spuriously start the second pattern one
        // position in and "12AB" would report a match.
        let (b, init, ends) = table(&[&[digit, digit, digit], &[upper, upper]]);
        let d_end = 1 << 2;
        let u_end = 1 << 4;
        assert_eq!(shift_and_matches(b"12AB", &b, init, ends), u_end);
        assert_eq!(shift_and_matches(b"123", &b, init, ends), d_end);
        assert_eq!(shift_and_matches(b"123 AB", &b, init, ends), d_end | u_end);
        assert_eq!(shift_and_matches(b"12 A", &b, init, ends), 0);
    }

    /// The serial loop, kept verbatim as the oracle the interleaved form must
    /// agree with on every haystack long enough to take it.
    fn serial_matches(bytes: &[u8], b: &[u64; 256], init: u64, ends: u64) -> u64 {
        let mut d: u64 = 0;
        let mut hit: u64 = 0;
        for &c in bytes {
            d = ((d << 1) | init) & b[c as usize];
            hit |= d & ends;
        }
        hit
    }

    #[test]
    fn interleaved_lanes_agree_with_a_serial_pass_at_every_segment_boundary() {
        // Long enough to take the interleaved path, and a length that is not a
        // multiple of `LANES` so the last lane covers the remainder.
        let n = PARALLEL_MIN + 37;
        let (b, init, ends) = table(&[&[digit, digit, digit], &[upper, upper]]);
        let seg = n / LANES;

        // A match placed to straddle each lane's boundary is the case the
        // overlap exists for: it starts in one lane's segment and ends past it.
        // Deleting the tail loop, or shortening `OVERLAP`, loses these.
        for boundary in (1..LANES).map(|l| l * seg) {
            for offset in [-3isize, -2, -1, 0, 1] {
                let at = boundary.wrapping_add_signed(offset);
                let mut h = vec![b' '; n];
                h[at..at + 3].copy_from_slice(b"123");
                assert_eq!(
                    shift_and_matches(&h, &b, init, ends),
                    serial_matches(&h, &b, init, ends),
                    "a match at {at} straddling the boundary at {boundary}"
                );
                assert_eq!(
                    shift_and_any(&h, &b, init, ends),
                    serial_matches(&h, &b, init, ends) != 0
                );
            }
        }

        // And a haystack with a match in every lane, which is what makes the
        // early exit in `shift_and_matches` fire on the interleaved path.
        let mut h = vec![b' '; n];
        for l in 0..LANES {
            let at = l * seg + 10;
            h[at..at + 3].copy_from_slice(b"123");
            h[at + 4..at + 6].copy_from_slice(b"AB");
        }
        assert_eq!(
            shift_and_matches(&h, &b, init, ends),
            serial_matches(&h, &b, init, ends)
        );
        assert_eq!(shift_and_matches(&h, &b, init, ends), ends);

        // A haystack with no match at all: the miss case the interleaving is
        // for, and the one a lane that silently skipped its segment would pass.
        let h = vec![b' '; n];
        assert_eq!(shift_and_matches(&h, &b, init, ends), 0);
        assert!(!shift_and_any(&h, &b, init, ends));
    }

    #[test]
    fn the_longest_possible_packing_still_straddles_a_lane_boundary() {
        // The packing bound is 64 positions, so a match starting at the last
        // byte of a lane's segment ends 63 bytes past it -- which is what fixes
        // `OVERLAP` at 63 rather than at whatever the test patterns happen to
        // need. Shortening it by one drops this match.
        let n = PARALLEL_MIN + 37;
        let sixty_four: Vec<Class> = vec![digit; 64];
        let (b, init, ends) = table(&[&sixty_four]);
        let seg = n / LANES;
        for boundary in (1..LANES).map(|l| l * seg) {
            let at = boundary - 1;
            let mut h = vec![b' '; n];
            h[at..at + 64].fill(b'7');
            assert_eq!(
                shift_and_matches(&h, &b, init, ends),
                ends,
                "a 64-byte match starting one byte before the boundary at {boundary}"
            );
        }
    }

    #[test]
    fn every_position_of_a_long_haystack_is_scanned_by_some_lane() {
        // One match at a time, walked across the whole haystack. A lane that
        // started or stopped a byte off would leave a position no lane covers,
        // and this is what finds it.
        let n = PARALLEL_MIN + 37;
        let (b, init, ends) = table(&[&[digit, digit, digit]]);
        for at in 0..n - 3 {
            let mut h = vec![b' '; n];
            h[at..at + 3].copy_from_slice(b"123");
            assert_eq!(
                shift_and_matches(&h, &b, init, ends),
                ends,
                "a match at {at} of {n} was not found"
            );
        }
    }

    #[test]
    fn a_pattern_ending_at_bit_63_still_reports() {
        // 64 positions exactly: the last pattern's end bit is the top of the
        // word, which `<< 1` would drop if it were read a step late.
        let sixty_two: Vec<Class> = vec![digit; 62];
        let (b, init, ends) = table(&[&sixty_two, &[upper, upper]]);
        let mut h = vec![b'x'];
        h.extend(iter::repeat_n(b'0', 62));
        assert_eq!(shift_and_matches(&h, &b, init, ends), 1 << 61);
        assert!(shift_and_any(b"xxABxx", &b, init, ends));
        assert_eq!(shift_and_matches(b"xxABxx", &b, init, ends), 1 << 63);
    }

    #[test]
    fn high_bytes_match_nothing_and_reset_the_state() {
        let (b, init, ends) = table(&[&[digit, digit]]);
        assert!(!shift_and_any("1\u{e9}1".as_bytes(), &b, init, ends));
        assert_eq!(b[0xC3], 0);
    }

    /// Unicode `\d`, as the proc macro's wide test would answer it: bit 0 and
    /// bit 1 are the two positions of a `\d{2}` packing.
    fn wide_two_digits(c: char) -> u64 {
        if c.is_numeric() { 0b11 } else { 0 }
    }

    #[test]
    fn a_wide_position_matches_a_multi_byte_character() {
        // `\d{2}` where `\d` is Unicode-aware. The ASCII half is in `b`; the
        // Arabic-Indic digits are only reachable through the wide test.
        let (b, init, ends) = table(&[&[digit, digit]]);
        assert!(shift_and_any_utf8(
            "x\u{664}\u{665}x",
            &b,
            init,
            ends,
            wide_two_digits
        ));
        assert_eq!(
            shift_and_matches_utf8("x\u{664}\u{665}x", &b, init, ends, wide_two_digits),
            ends
        );
        // Mixed ASCII and non-ASCII across the same two positions.
        assert!(shift_and_any_utf8(
            "7\u{665}",
            &b,
            init,
            ends,
            wide_two_digits
        ));
        // The byte-stepped pass cannot see this at all, which is the whole point.
        assert!(!shift_and_any(
            "x\u{664}\u{665}x".as_bytes(),
            &b,
            init,
            ends
        ));
    }

    #[test]
    fn a_multi_byte_character_advances_the_state_exactly_once() {
        // `\d` then a lowercase letter. `U+0664` is two bytes; if the second
        // byte stepped `D` as well, the letter would land a position late and
        // nothing would match.
        fn lower(c: u8) -> bool {
            c.is_ascii_lowercase()
        }
        /// Only position 0 is a class that reaches past ASCII.
        fn wide_first_digit(c: char) -> u64 {
            u64::from(c.is_numeric())
        }
        let (b, init, ends) = table(&[&[digit, lower, lower, lower, lower, lower]]);
        assert!(shift_and_any_utf8(
            "\u{664}abcde",
            &b,
            init,
            ends,
            wide_first_digit
        ));
        assert!(!shift_and_any_utf8(
            "\u{664}\u{664}bcde",
            &b,
            init,
            ends,
            wide_first_digit
        ));
    }

    #[test]
    fn a_character_outside_every_wide_class_clears_the_state() {
        let (b, init, ends) = table(&[&[digit, digit]]);
        assert!(!shift_and_any_utf8(
            "1\u{e9}1",
            &b,
            init,
            ends,
            wide_two_digits
        ));
        assert_eq!(
            shift_and_matches_utf8("1\u{e9}1", &b, init, ends, wide_two_digits),
            0
        );
    }

    #[test]
    fn the_utf8_pass_agrees_with_the_byte_pass_on_ascii() {
        let (b, init, ends) = table(&[&[digit, digit, digit], &[upper, upper]]);
        // No character here is above `U+007F`, so the wide test is never
        // consulted and both passes must give the same answer.
        for h in ["12AB", "123", "123 AB", "12 A", ""] {
            assert_eq!(
                shift_and_any_utf8(h, &b, init, ends, wide_two_digits),
                shift_and_any(h.as_bytes(), &b, init, ends),
                "any disagreed on {h:?}"
            );
            assert_eq!(
                shift_and_matches_utf8(h, &b, init, ends, wide_two_digits),
                shift_and_matches(h.as_bytes(), &b, init, ends),
                "matches disagreed on {h:?}"
            );
        }
    }

    #[test]
    fn the_interleaved_utf8_lanes_agree_with_a_serial_pass() {
        let (b, init, ends) = table(&[&[digit, digit, digit], &[upper, upper]]);
        // Multi-byte characters throughout, so the lane boundaries land inside
        // UTF-8 sequences and have to be rounded down. A lane starting
        // mid-sequence would decode nonsense; one rounded the wrong way would
        // walk off the segment.
        let filler = "\u{00e9}\u{20ac}\u{1f600}x ";
        let mut h = String::new();
        while h.len() < PARALLEL_MIN + 200 {
            h.push_str(filler);
        }
        let n = h.len();
        let seg = n / LANES;

        assert!(!shift_and_any_utf8(&h, &b, init, ends, wide_two_digits));
        assert_eq!(
            shift_and_matches_utf8(&h, &b, init, ends, wide_two_digits),
            0
        );

        // A match placed at every character boundary in turn, including the
        // ones straddling each lane's segment end.
        for boundary in (1..LANES).map(|l| l * seg) {
            for back in 0..12usize {
                let mut at = boundary.saturating_sub(back);
                while !h.is_char_boundary(at) {
                    at -= 1;
                }
                let mut probe = h.clone();
                let span: usize = probe[at..].chars().take(3).map(char::len_utf8).sum();
                probe.replace_range(at..at + span, "123");
                assert!(
                    shift_and_any_utf8(&probe, &b, init, ends, wide_two_digits),
                    "a match at {at} near the boundary at {boundary}"
                );
                assert_eq!(
                    shift_and_matches_utf8(&probe, &b, init, ends, wide_two_digits),
                    1 << 2,
                    "a match at {at} near the boundary at {boundary}"
                );
            }
        }

        // Every lane hit, which is what makes the early exit fire.
        let mut probe = h.clone();
        for l in 0..LANES {
            let mut at = l * seg + 40;
            while !probe.is_char_boundary(at) {
                at -= 1;
            }
            let span: usize = probe[at..].chars().take(6).map(char::len_utf8).sum();
            probe.replace_range(at..at + span, "123 AB");
        }
        assert_eq!(
            shift_and_matches_utf8(&probe, &b, init, ends, wide_two_digits),
            ends
        );
    }

    #[test]
    fn the_interleaved_utf8_lanes_agree_with_the_byte_lanes_on_ascii() {
        let (b, init, ends) = table(&[&[digit, digit, digit], &[upper, upper]]);
        // Long enough for both to take the interleaved path, all ASCII, so the
        // two must still agree character for character and byte for byte.
        let mut h = "x q ".repeat(PARALLEL_MIN);
        for at in [7usize, PARALLEL_MIN, PARALLEL_MIN * 2 + 3, h.len() - 5] {
            let mut probe = h.clone();
            probe.replace_range(at..at + 3, "123");
            assert_eq!(
                shift_and_matches_utf8(&probe, &b, init, ends, wide_two_digits),
                shift_and_matches(probe.as_bytes(), &b, init, ends),
                "matches disagreed with a match at {at}"
            );
            assert_eq!(
                shift_and_any_utf8(&probe, &b, init, ends, wide_two_digits),
                shift_and_any(probe.as_bytes(), &b, init, ends),
                "any disagreed with a match at {at}"
            );
        }
        h.truncate(PARALLEL_MIN + 1);
        assert_eq!(
            shift_and_matches_utf8(&h, &b, init, ends, wide_two_digits),
            shift_and_matches(h.as_bytes(), &b, init, ends)
        );
    }

    #[test]
    fn the_utf8_pass_reports_matches_found_after_the_first_chunk() {
        // Longer than `CHUNK`, so the answer has to survive the chunk boundary
        // bookkeeping in both the mid-loop and the trailing test.
        let (b, init, ends) = table(&[&[digit, digit], &[upper, upper]]);
        let mut h = "x".repeat(CHUNK * 2 + 7);
        h.push_str("12");
        assert!(shift_and_any_utf8(&h, &b, init, ends, wide_two_digits));
        assert_eq!(
            shift_and_matches_utf8(&h, &b, init, ends, wide_two_digits),
            1 << 1
        );
        // And a match inside the first chunk still short-circuits correctly.
        let early = format!("12AB{}", "x".repeat(CHUNK * 3));
        assert!(shift_and_any_utf8(&early, &b, init, ends, wide_two_digits));
        assert_eq!(
            shift_and_matches_utf8(&early, &b, init, ends, wide_two_digits),
            ends
        );
    }

    #[test]
    fn matches_stops_early_once_every_pattern_is_seen() {
        // Not observable except by timing, so assert the equivalent invariant:
        // the answer does not depend on how much haystack follows the last
        // pattern's first match.
        let (b, init, ends) = table(&[&[digit, digit], &[upper, upper]]);
        assert_eq!(shift_and_matches(b"12AB", &b, init, ends), ends);
        assert_eq!(
            shift_and_matches(b"12AB and a great deal more text", &b, init, ends),
            ends
        );
    }

    /// `CHUNK` is how often the accumulated `seen` register is tested and
    /// cleared, so it is exactly where a match can be found and then thrown
    /// away before anyone looks at it. Nothing pinned the boundary: the existing
    /// coverage plants matches comfortably inside chunks.
    ///
    /// A match ending at `CHUNK - 1` is tested by the first flush, one ending at
    /// `CHUNK` is the first observation after it, and `CHUNK + 1` is the second.
    /// Off-by-one in either direction on the flush drops one of the three.
    #[test]
    fn a_match_is_found_on_either_side_of_every_chunk_boundary() {
        let (b, init, ends) = table(&[&[digit, digit, digit]]);

        for len in [CHUNK, PARALLEL_MIN + CHUNK] {
            for end in [CHUNK - 1, CHUNK, CHUNK + 1, 2 * CHUNK, 2 * CHUNK + 1] {
                if end >= len {
                    continue;
                }
                let mut h = vec![b'x'; len];
                h[end - 2..=end].copy_from_slice(b"123");

                assert!(
                    shift_and_any(&h, &b, init, ends),
                    "byte scan lost a match ending at {end} in {len} bytes"
                );
                assert_eq!(
                    shift_and_matches(&h, &b, init, ends),
                    ends,
                    "byte matches lost a match ending at {end} in {len} bytes"
                );

                let text = String::from_utf8(h).expect("ASCII");
                assert!(
                    shift_and_any_utf8(&text, &b, init, ends, wide_two_digits),
                    "utf8 scan lost a match ending at {end} in {len} bytes"
                );
                assert_eq!(
                    shift_and_matches_utf8(&text, &b, init, ends, wide_two_digits),
                    ends,
                    "utf8 matches lost a match ending at {end} in {len} bytes"
                );
            }
        }
    }
}
