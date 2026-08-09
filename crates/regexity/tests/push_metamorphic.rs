//! Metamorphic testing for sans-io push matching.
//!
//! Push matching has no external oracle and does not need one. Pushing a haystack
//! in blocks must produce exactly the matches one whole-haystack call produces —
//! for *every* way of cutting it into blocks — so the oracle is `regexity`
//! itself, run the ordinary way:
//!
//! > For all patterns `P`, haystacks `H` and chunkings `C` of `H`,
//! > `P::pusher()` pushed `C` reports exactly `P.find_iter(H)`.
//!
//! A boundary bug *is*, by construction, a chunking that disagrees. So
//! enumerating split points exhaustively finds the entire bug class rather than
//! sampling it, which is unusual enough to be worth exploiting: the tests below
//! enumerate **every** chunking of short haystacks, not a random selection.
//!
//! Two hazards drive most of the cases:
//!
//! - `$`, `\z` and `\Z` compile to a test against the end of the slice the
//!   matcher is handed, so a windowed search would satisfy them at every block
//!   boundary. Anything that further input could still change has to be withheld
//!   until `finish()`.
//! - `\A` and `^` compile to a test against position 0, so a search that starts
//!   at window offset 0 after a prefix has been discarded would assert
//!   start-of-input in the middle of it.
//!
//! Both are invisible with one chunk and appear immediately with two, which is
//! why the chunkings rather than the patterns carry the weight here.

#![allow(
    clippy::missing_panics_doc,
    clippy::missing_docs_in_private_items,
    clippy::cast_possible_truncation,
    missing_docs,
    reason = "test code: offsets are absolute u64 but every fixture here is a few \
              hundred bytes, and the assertions are the documentation"
)]

use regexity::{Push, Pushable, Regex, regex};

/// Every way of cutting `len` into non-empty pieces, as a list of cut points.
///
/// Exponential in `len`, so callers keep haystacks short — that is the whole
/// bargain: a haystack of 12 bytes has 2048 chunkings and every one is checked.
fn all_chunkings(len: usize) -> Vec<Vec<usize>> {
    let mut out = Vec::new();
    if len == 0 {
        out.push(Vec::new());
        return out;
    }
    // Each interior position is independently a cut or not.
    for mask in 0u32..(1u32 << (len.saturating_sub(1)).min(20)) {
        let mut cuts = Vec::new();
        for i in 1..len {
            if mask & (1 << (i - 1)) != 0 {
                cuts.push(i);
            }
        }
        out.push(cuts);
    }
    out
}

/// Push `hay` at a generated push matcher in blocks cut at `cuts`, collecting
/// reported spans.
fn push_spans<P: Push<str>>(hay: &str, cuts: &[usize]) -> Vec<(usize, usize)> {
    let mut p = P::default();
    let mut got = Vec::new();
    let mut prev = 0usize;
    for &c in cuts.iter().chain(core::iter::once(&hay.len())) {
        p.push(&hay[prev..c], |m| {
            got.push((m.start() as usize, m.end() as usize));
        });
        prev = c;
    }
    p.finish(|m| got.push((m.start() as usize, m.end() as usize)));
    got
}

/// What a single whole-haystack search reports.
fn whole_spans<R: Regex<str>>(re: &R, hay: &str) -> Vec<(usize, usize)> {
    re.find_iter(hay).map(|m| (m.start(), m.end())).collect()
}

/// Assert the push property over every chunking of every haystack.
fn check<R: Regex<str>, P: Push<str>>(oracle: &R, name: &str, haystacks: &[&str]) {
    for hay in haystacks {
        // Only cut on character boundaries; a `str` block cannot split one.
        let want = whole_spans(oracle, hay);
        for cuts in all_chunkings(hay.len()) {
            if cuts.iter().any(|&c| !hay.is_char_boundary(c)) {
                continue;
            }
            let got = push_spans::<P>(hay, &cuts);
            assert_eq!(
                got, want,
                "{name}: pushing {hay:?} in blocks cut at {cuts:?} disagrees with \
                 a whole-haystack search"
            );
        }
    }
}

regex!(Date, r"\d{4}-\d{2}-\d{2}", push);
regex!(Word, r"[a-z]{1,4}", push);
regex!(Pair, r"(a{1,2}?b){1,3}", push);
regex!(StartAnchored, r"^ab", push);
regex!(EndAnchored, r"ab$", push);
regex!(BothAnchored, r"^a{1,4}$", push);
regex!(Boundary, r"\bcat\b", push);
regex!(Optional, r"a[bc]?d", push);
regex!(Alt, r"cat|dog|c", push);
regex!(Empty, r"x{0,2}", push);
regex!(Unicode, r"[é€a]{1,3}", push);
regex!(Lookbehind, r"(?<=ab)c", dialect = DotNet, push);
regex!(Lookahead, r"a(?=bc)", dialect = DotNet, push);
regex!(MultiLine, r"(?m)^ab", push);
regex!(EndZ, r"ab\z", dialect = DotNet, push);

#[test]
fn every_chunking_agrees_with_a_whole_haystack_search() {
    check::<_, <Date as Pushable>::Pusher>(
        &Date,
        "Date",
        &["2024-01-31", "x2024-01-31y", "24-01-3"],
    );
    check::<_, <Word as Pushable>::Pusher>(&Word, "Word", &["abcdefg", "a b cd", "", "z"]);
    check::<_, <Pair as Pushable>::Pusher>(&Pair, "Pair", &["aabab", "ab", "aaab"]);
    check::<_, <Optional as Pushable>::Pusher>(&Optional, "Optional", &["abd acd ad a d", "abd"]);
    check::<_, <Alt as Pushable>::Pusher>(&Alt, "Alt", &["catdogc", "cadog", "ccc"]);
    check::<_, <Unicode as Pushable>::Pusher>(&Unicode, "Unicode", &["aé€a", "é€", "aaa"]);
}

/// The anchor cases are the point of the exercise: `^` and `$` are decided
/// against the *slice*, so a windowed search gets them wrong unless the buffer
/// layer withholds and offsets correctly.
#[test]
fn anchors_are_not_confused_by_block_boundaries() {
    check::<_, <StartAnchored as Pushable>::Pusher>(
        &StartAnchored,
        "StartAnchored",
        &["ab", "xab", "abab", "a"],
    );
    check::<_, <EndAnchored as Pushable>::Pusher>(
        &EndAnchored,
        "EndAnchored",
        &["ab", "abx", "abab", "b"],
    );
    check::<_, <BothAnchored as Pushable>::Pusher>(
        &BothAnchored,
        "BothAnchored",
        &["aa", "aaaaa", "aab", ""],
    );
    check::<_, <EndZ as Pushable>::Pusher>(&EndZ, "EndZ", &["ab", "abx", "xab"]);
    check::<_, <MultiLine as Pushable>::Pusher>(
        &MultiLine,
        "MultiLine",
        &["ab\nab", "x\nab", "ab"],
    );
}

/// `\b` and lookaround read outside the match, so they are the cases that fail
/// if leading context is dropped too eagerly.
#[test]
fn assertions_reading_outside_the_match_survive_trimming() {
    check::<_, <Boundary as Pushable>::Pusher>(
        &Boundary,
        "Boundary",
        &["cat", "a cat b", "cats", "xcat"],
    );
    check::<_, <Lookbehind as Pushable>::Pusher>(
        &Lookbehind,
        "Lookbehind",
        &["abc", "xabc", "ac", "abcabc"],
    );
    check::<_, <Lookahead as Pushable>::Pusher>(
        &Lookahead,
        "Lookahead",
        &["abc", "xabc", "ab", "abcabc"],
    );
}

/// An empty match must advance, or the window would report it forever — and it
/// must advance by the same rule the ordinary search uses.
#[test]
fn empty_matches_advance_the_same_way() {
    check::<_, <Empty as Pushable>::Pusher>(&Empty, "Empty", &["", "x", "xx", "axa", "xxx"]);
}

/// Guards the suite against passing because nothing ever matched. Every pattern
/// above is meant to match somewhere; if a refactor silently stopped reporting
/// matches at all, every `assert_eq!` above would compare two empty vectors and
/// pass.
#[test]
fn the_property_is_not_vacuous() {
    let mut total = 0usize;
    let mut multi = 0usize;
    for (n, hay) in [
        (whole_spans(&Date, "2024-01-31 1999-12-25").len(), "date"),
        (whole_spans(&Word, "abcdefg").len(), "word"),
        (whole_spans(&Boundary, "a cat b cat").len(), "boundary"),
        (whole_spans(&Alt, "catdogc").len(), "alt"),
    ] {
        assert!(n > 0, "{hay} never matches, so its cases prove nothing");
        total += n;
        multi += usize::from(n > 1);
    }
    assert!(
        total >= 8,
        "expected a decent number of matches, got {total}"
    );
    assert!(
        multi >= 3,
        "at least three patterns should match more than once, so that \
         cross-boundary suppression is actually exercised"
    );

    // And the chunkings themselves must be plural, or "every chunking" is one.
    assert_eq!(all_chunkings(1).len(), 1);
    assert_eq!(all_chunkings(4).len(), 8);
    assert_eq!(all_chunkings(10).len(), 512);
}

/// The footprint is a compile-time constant, not a function of how much input
/// arrives — which is the entire reason the window is sized from the pattern.
#[test]
fn the_footprint_is_fixed_and_does_not_grow_with_the_input() {
    const WINDOW: usize = <<Date as Pushable>::Pusher as Push>::WINDOW;
    // A compile-time relation deserves a compile-time check.
    const _: () = assert!(WINDOW >= <<Date as Pushable>::Pusher as Push>::RETENTION);

    let block = "2024-01-31 filler text that never matches ";
    // Derived from the window, not a fixed count, so that resizing the window
    // cannot quietly make "dwarfs" false.
    let blocks = 100 * WINDOW / block.len() + 1;
    let mut p = Date::pusher();
    let mut found = 0usize;
    for _ in 0..blocks {
        p.push(block, |_| found += 1);
    }
    p.finish(|_| found += 1);

    assert_eq!(found, blocks, "one date per block");
    assert_eq!(p.position(), (blocks * block.len()) as u64);
    assert!(
        p.position() > 100 * WINDOW as u64,
        "the input must dwarf the window for this to say anything: pushed {} \
         bytes through a {WINDOW}-byte window",
        p.position()
    );
    // `size_of` is the whole allocation: there is no heap behind it.
    assert!(
        size_of::<<Date as Pushable>::Pusher>() <= WINDOW + 64,
        "footprint {} exceeds the window plus its cursors",
        size_of::<<Date as Pushable>::Pusher>()
    );
}

/// A push matcher is reusable: `reset` starts a fresh input rather than
/// requiring a new value, which is what makes it usable from a pool.
#[test]
fn reset_starts_a_fresh_input() {
    let hay = "x 2024-01-31 y";
    let want = whole_spans(&Date, hay);

    let mut p = Date::pusher();
    let mut first = Vec::new();
    p.push(hay, |m| first.push((m.start() as usize, m.end() as usize)));
    p.finish(|m| first.push((m.start() as usize, m.end() as usize)));
    assert_eq!(first, want);

    p.reset();
    assert_eq!(p.position(), 0, "reset rewinds the absolute position");

    let mut second = Vec::new();
    p.push(hay, |m| second.push((m.start() as usize, m.end() as usize)));
    p.finish(|m| second.push((m.start() as usize, m.end() as usize)));
    assert_eq!(second, want, "a reset matcher behaves like a new one");
}

/// Everything above uses haystacks shorter than the retention window, so the
/// buffer never trims and the `\A` guard is never put under load. These
/// haystacks are long enough to force many trims, which is where discarding a
/// prefix could start reporting `^` in the middle of the input or drop the
/// context `\b` and lookbehind read.
///
/// Exhaustive chunking is out of the question at this length (2^n), so the split
/// points are sampled from a fixed-seed generator: reproducible, and dense
/// enough that a boundary bug would have to survive thousands of independent
/// cuts to go unnoticed.
#[test]
fn long_haystacks_with_sampled_chunkings() {
    let mut rng = 0x2545_F491_4F6C_DD1Du64;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        rng
    };

    let filler = "the quick brown fox jumps over 13 lazy dogs; cat catalog ab abc ";
    // Enough repeats to clear four windows, derived so that resizing the window
    // cannot make the trimming check below vacuous.
    let reps = 4 * <<Word as Pushable>::Pusher as Push>::WINDOW / filler.len() + 2;
    let long: String = core::iter::repeat_n(filler, reps).collect();
    let mixed = format!("ab{long}ab\nab{long}cat abc 2024-01-31 end");

    let mut trimmed = false;
    for hay in [long.as_str(), mixed.as_str()] {
        for _ in 0..40 {
            let mut cuts = Vec::new();
            let mut at = 0usize;
            while at < hay.len() {
                // Block sizes across the interesting range: sub-byte-class,
                // around the retention window, and well beyond it.
                at += 1 + (next() % 37) as usize;
                if at < hay.len() && hay.is_char_boundary(at) {
                    cuts.push(at);
                }
            }
            for (name, want, got) in [
                (
                    "Word",
                    whole_spans(&Word, hay),
                    push_spans::<<Word as Pushable>::Pusher>(hay, &cuts),
                ),
                (
                    "StartAnchored",
                    whole_spans(&StartAnchored, hay),
                    push_spans::<<StartAnchored as Pushable>::Pusher>(hay, &cuts),
                ),
                (
                    "MultiLine",
                    whole_spans(&MultiLine, hay),
                    push_spans::<<MultiLine as Pushable>::Pusher>(hay, &cuts),
                ),
                (
                    "Boundary",
                    whole_spans(&Boundary, hay),
                    push_spans::<<Boundary as Pushable>::Pusher>(hay, &cuts),
                ),
                (
                    "Lookbehind",
                    whole_spans(&Lookbehind, hay),
                    push_spans::<<Lookbehind as Pushable>::Pusher>(hay, &cuts),
                ),
                (
                    "Date",
                    whole_spans(&Date, hay),
                    push_spans::<<Date as Pushable>::Pusher>(hay, &cuts),
                ),
            ] {
                assert_eq!(
                    got.len(),
                    want.len(),
                    "{name}: pushing a {}-byte haystack in {} blocks found {} \
                     matches, not {}",
                    hay.len(),
                    cuts.len() + 1,
                    got.len(),
                    want.len()
                );
                assert_eq!(
                    got,
                    want,
                    "{name}: pushing disagrees at {} blocks",
                    cuts.len() + 1
                );
            }
        }

        // The point of the long haystacks: the input is far larger than the
        // window, so it cannot have been processed without discarding a prefix.
        // If trimming had not happened the copy would have run out of room.
        trimmed |= hay.len() > 4 * <<Word as Pushable>::Pusher as Push>::WINDOW;
    }
    assert!(
        trimmed,
        "the haystacks fit in the window, so this test never exercised \
         prefix discarding"
    );
}

/// `^` must match at absolute offset 0 and nowhere else, which is the assertion
/// most likely to break under trimming: `\A` compiles to `pos == 0`, and the
/// window's position 0 stops being the input's after the first discard.
#[test]
fn a_start_anchor_fires_only_at_the_true_start_of_input() {
    // `ab` appears again mid-input, not just at the ends: a window opening
    // exactly there is how a lost start-of-input distinction shows up.
    let hay = format!("ab{0}ab{0}ab", "x".repeat(200));
    let want = whole_spans(&StartAnchored, &hay);
    assert_eq!(want, vec![(0, 2)], "the fixture should match only at 0");

    for block in (1usize..=24).chain([31, 64, 100, 401]) {
        let mut p = StartAnchored::pusher();
        let mut got = Vec::new();
        for chunk in hay.as_bytes().chunks(block) {
            let text = core::str::from_utf8(chunk).expect("ASCII fixture");
            p.push(text, |m| got.push((m.start() as usize, m.end() as usize)));
        }
        p.finish(|m| got.push((m.start() as usize, m.end() as usize)));
        assert_eq!(got, want, "`^ab` in {block}-byte blocks");
    }
}

/// `regex!` is routinely invoked inside a function body, where an item the
/// macro emits cannot reach the matcher through `super::` — that path resolves
/// to the enclosing module and skips the function scope entirely. So the pusher
/// must be a sibling item, and this declares one where that distinction bites.
#[test]
fn a_pusher_declared_inside_a_function_body_resolves() {
    regex!(Local, r"\d{2}", push);

    let mut got = Vec::new();
    let mut p = Local::pusher();
    p.push("a12b34", |m| {
        got.push((m.start() as usize, m.end() as usize));
    });
    p.finish(|m| got.push((m.start() as usize, m.end() as usize)));
    assert_eq!(got, vec![(1, 3), (4, 6)], "pusher declared in a fn body");

    // Naming the type, not just calling `pusher()`, is the other half of the
    // resolution: it is what an in-body caller writes to store one.
    let _: <Local as Pushable>::Pusher = Local::pusher();
}

/// Everything above pushes `str`. The `bytes` haystack is a different path
/// through the window — `from_bytes` is the identity rather than a UTF-8
/// revalidation, `floor_valid` is a no-op rather than a walk back to a character
/// boundary, and empty matches step one byte rather than one character — so it
/// gets the same enumeration rather than being assumed to follow.
mod bytes {
    use regexity::{Push, Pushable, Regex, regex};

    use super::all_chunkings;

    regex!(BDate, r"\d{4}-\d{2}-\d{2}", bytes, push);
    regex!(BWord, r"[a-z]{1,4}", bytes, push);
    regex!(BEmpty, r"x{0,2}", bytes, push);
    regex!(BStart, r"^ab", bytes, push);
    regex!(BEnd, r"ab$", bytes, push);
    regex!(BBoundary, r"\bcat\b", bytes, push);

    fn push_spans<P: Push<[u8]>>(hay: &[u8], cuts: &[usize]) -> Vec<(usize, usize)> {
        let mut p = P::default();
        let mut got = Vec::new();
        let mut prev = 0usize;
        for &c in cuts.iter().chain(core::iter::once(&hay.len())) {
            p.push(&hay[prev..c], |m| {
                got.push((m.start() as usize, m.end() as usize));
            });
            prev = c;
        }
        p.finish(|m| got.push((m.start() as usize, m.end() as usize)));
        got
    }

    fn check<R: Regex<[u8]>, P: Push<[u8]>>(oracle: &R, name: &str, haystacks: &[&[u8]]) {
        for hay in haystacks {
            let want: Vec<_> = oracle
                .find_iter(hay)
                .map(|m| (m.start(), m.end()))
                .collect();
            for cuts in all_chunkings(hay.len()) {
                let got = push_spans::<P>(hay, &cuts);
                assert_eq!(
                    got, want,
                    "{name}: pushing {hay:?} in blocks cut at {cuts:?} disagrees \
                     with a whole-haystack search"
                );
            }
        }
    }

    #[test]
    fn every_chunking_agrees_over_byte_haystacks() {
        check::<_, <BDate as Pushable<[u8]>>::Pusher>(
            &BDate,
            "BDate",
            &[b"2024-01-31", b"x2024-01-31y"],
        );
        check::<_, <BWord as Pushable<[u8]>>::Pusher>(
            &BWord,
            "BWord",
            &[b"abcdefg", b"a b cd", b"", b"z"],
        );
        check::<_, <BEmpty as Pushable<[u8]>>::Pusher>(
            &BEmpty,
            "BEmpty",
            &[b"", b"x", b"xx", b"axa"],
        );
        check::<_, <BStart as Pushable<[u8]>>::Pusher>(
            &BStart,
            "BStart",
            &[b"ab", b"xab", b"abab"],
        );
        check::<_, <BEnd as Pushable<[u8]>>::Pusher>(&BEnd, "BEnd", &[b"ab", b"abx", b"abab"]);
        check::<_, <BBoundary as Pushable<[u8]>>::Pusher>(
            &BBoundary,
            "BBoundary",
            &[b"cat", b"a cat b", b"xcat"],
        );
    }

    /// Bytes that are not valid UTF-8 are exactly what the `bytes` mode exists
    /// for, and exactly what would panic if the window revalidated them as
    /// `str`. A block boundary in the middle of an invalid sequence is the case
    /// that would catch a wrong `Haystack::from_bytes`.
    #[test]
    fn invalid_utf8_passes_through_the_window() {
        let hay: &[u8] = b"\xff\xfe cat \x80\x80 2024-01-31 \xc3\x28 cat";
        let want: Vec<_> = BBoundary
            .find_iter(hay)
            .map(|m| (m.start(), m.end()))
            .collect();
        assert_eq!(want.len(), 2, "the fixture should match twice");

        for block in 1usize..=9 {
            let cuts: Vec<usize> = (block..hay.len()).step_by(block).collect();
            assert_eq!(
                push_spans::<<BBoundary as Pushable<[u8]>>::Pusher>(hay, &cuts),
                want,
                "`\\bcat\\b` over invalid UTF-8 in {block}-byte blocks"
            );
        }
    }
}

/// "Sans-io, no allocation" is the claim the whole design rests on, so it is
/// measured rather than asserted: a counting allocator is armed around the push
/// calls and must observe nothing.
///
/// The callback deliberately does no work that could allocate, since the point
/// is to attribute every allocation to the matcher.
mod no_alloc {
    use core::alloc::{GlobalAlloc, Layout};
    use core::cell::Cell;
    use std::alloc::System;

    use regexity::{Push, Pushable, regex};

    // Thread-local rather than global: the test harness runs tests in parallel
    // threads, and a global flag would count allocations made by whichever
    // unrelated test happened to be running at the time.
    thread_local! {
        static ARMED: Cell<bool> = const { Cell::new(false) };
        static ALLOCS: Cell<usize> = const { Cell::new(0) };
    }

    struct Counting;

    // SAFETY: every method forwards to `System` unchanged, so the allocator
    // contract is `System`'s. `try_with` is used because thread-local state may
    // already have been destroyed during thread teardown, in which case the
    // allocation is simply not counted rather than re-entering TLS setup.
    unsafe impl GlobalAlloc for Counting {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            let armed = ARMED.try_with(Cell::get).unwrap_or(false);
            if armed {
                let _ = ALLOCS.try_with(|c| c.set(c.get() + 1));
            }
            // SAFETY: `layout` is forwarded exactly as received.
            unsafe { System.alloc(layout) }
        }

        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            // SAFETY: `ptr` and `layout` are forwarded exactly as received.
            unsafe { System.dealloc(ptr, layout) };
        }
    }

    #[global_allocator]
    static ALLOC: Counting = Counting;

    /// Count allocations made on this thread while `f` runs.
    fn allocations(f: impl FnOnce()) -> usize {
        ALLOCS.set(0);
        ARMED.set(true);
        f();
        ARMED.set(false);
        ALLOCS.get()
    }

    // A pattern per test. The one-off prefilter build is cached per pattern, so
    // sharing one between tests would make whichever ran first pay for it and
    // the measurement would depend on scheduling.
    regex!(Warm, r"\d{4}-\d{2}-\d{2}", push);
    regex!(Cold, r"\d{4}/\d{2}/\d{2}", push);

    const BLOCK: &str = "2024-01-31 filler text that never matches ";
    const COLD_BLOCK: &str = "2024/01/31 filler text that never matches ";

    #[test]
    fn pushing_never_allocates() {
        let mut p = Warm::pusher();
        // The one-off prefilter build is not a push cost; `constructing_never_
        // allocates` is what pins it.
        p.push(BLOCK, |_| {});
        p.reset();

        let mut found = 0usize;

        let n = allocations(|| {
            for _ in 0..200 {
                p.push(BLOCK, |_| found += 1);
            }
            p.finish(|_| found += 1);
        });

        assert_eq!(
            found, 200,
            "the fixture must actually match, or this is vacuous"
        );
        assert_eq!(
            n,
            0,
            "pushing {} bytes allocated {n} times",
            200 * BLOCK.len()
        );
    }

    /// Construction is measured separately, because an inline window means
    /// `default()` has nothing to allocate either — which is the property that
    /// makes a push matcher usable from a pool or on the stack.
    ///
    /// One allocation is expected on the very first search *of the process*: the
    /// matcher builds its literal prefilter once per pattern behind a
    /// `OnceLock`. That is shared with ordinary matching and is not a push cost,
    /// so it is warmed up before measuring — and the assertion that the warm-up
    /// is what absorbed it keeps this from quietly hiding a real regression.
    #[test]
    fn constructing_never_allocates() {
        let cold = allocations(|| {
            let mut p = Cold::pusher();
            p.push(COLD_BLOCK, |_| {});
            p.finish(|_| {});
        });
        assert!(
            cold <= 1,
            "first use allocated {cold} times, more than the one-off prefilter \
             setup this accounts for"
        );

        let warm = allocations(|| {
            let mut p = Cold::pusher();
            p.push(COLD_BLOCK, |_| {});
            p.finish(|_| {});
            p.reset();
        });
        assert_eq!(
            warm, 0,
            "constructing and driving a push matcher allocated {warm} times \
             after the prefilter was already built"
        );
    }

    /// Guards both tests above against a broken counter: the same measurement
    /// over something that certainly allocates must be non-zero.
    #[test]
    fn the_counter_actually_counts() {
        let mut v = Vec::new();
        let n = allocations(|| v = (0..1024u32).map(|i| i as u8).collect());
        assert_eq!(v.len(), 1024);
        assert!(
            n > 0,
            "the allocator hook never fired, so the no-alloc tests prove nothing"
        );
    }
}

/// The same property, one level up: replacing and splitting a stream must
/// produce what replacing and splitting the whole haystack produces.
///
/// This is not implied by the search property. Search reports spans; these two
/// emit *bytes*, and the bytes between matches are exactly what search never has
/// to account for. A driver that reported every match correctly could still flush
/// the gaps at the wrong moment, emit a stretch twice, or drop the tail — none
/// of which the span comparison above can see.
///
/// Both use the enumeration the search tests already pin, so what is under test
/// here is only the output bookkeeping.
mod streaming {
    use regexity::{Fields, Push, Pushable, Regex, regex};

    use super::{Alt, Optional, StartAnchored};
    use super::{Boundary, Pair, Unicode, Word};
    use super::{Date, Empty, EndAnchored, all_chunkings};

    regex!(Group, r"(\d{2})-(\d{2})", push);

    /// Replace over a stream, cutting the input at `cuts`.
    fn streamed_replace<P: Push<str>>(hay: &str, cuts: &[usize], template: &str) -> String {
        let mut p = P::default();
        let mut out = String::new();
        let mut rep = template;
        let mut prev = 0usize;
        for &c in cuts.iter().chain(core::iter::once(&hay.len())) {
            p.push_replace(&hay[prev..c], &mut rep, &mut out);
            prev = c;
        }
        p.finish_replace(&mut rep, &mut out);
        out
    }

    /// Split over a stream, cutting the input at `cuts`.
    fn streamed_split<P: Push<str>>(hay: &str, cuts: &[usize]) -> Vec<String> {
        let mut p = P::default();
        let mut out = Fields::<str>::new();
        let mut prev = 0usize;
        for &c in cuts.iter().chain(core::iter::once(&hay.len())) {
            p.push_split(&hay[prev..c], &mut out);
            prev = c;
        }
        p.finish_split(&mut out);
        out.into_vec()
    }

    fn check<R: Regex<str>, P: Push<str>>(
        oracle: &R,
        name: &str,
        template: &str,
        haystacks: &[&str],
    ) {
        for hay in haystacks {
            let want_replaced = oracle.replace_all(hay, template).into_owned();
            let want_fields: Vec<String> = oracle.split(hay).map(alloc_string).collect();
            for cuts in all_chunkings(hay.len()) {
                if cuts.iter().any(|&c| !hay.is_char_boundary(c)) {
                    continue;
                }
                assert_eq!(
                    streamed_replace::<P>(hay, &cuts, template),
                    want_replaced,
                    "{name}: replacing {hay:?} in blocks cut at {cuts:?} disagrees \
                     with a whole-haystack replace_all"
                );
                assert_eq!(
                    streamed_split::<P>(hay, &cuts),
                    want_fields,
                    "{name}: splitting {hay:?} in blocks cut at {cuts:?} disagrees \
                     with a whole-haystack split"
                );
            }
        }
    }

    fn alloc_string(s: &str) -> String {
        s.to_owned()
    }

    #[test]
    fn every_chunking_agrees_with_a_whole_haystack_replace_and_split() {
        check::<_, <Date as Pushable>::Pusher>(
            &Date,
            "Date",
            "<D>",
            &["2024-01-31", "x2024-01-31y", "24-01-3"],
        );
        check::<_, <Word as Pushable>::Pusher>(&Word, "Word", "-", &["abcdefg", "a b cd", "", "z"]);
        check::<_, <Pair as Pushable>::Pusher>(&Pair, "Pair", "P", &["aabab", "ab", "aaab"]);
        check::<_, <Optional as Pushable>::Pusher>(
            &Optional,
            "Optional",
            "",
            &["abd acd ad", "abd"],
        );
        check::<_, <Alt as Pushable>::Pusher>(&Alt, "Alt", "*", &["catdogc", "cadog", "ccc"]);
        check::<_, <Unicode as Pushable>::Pusher>(&Unicode, "Unicode", "u", &["aé€a", "é€", "aaa"]);
        check::<_, <Boundary as Pushable>::Pusher>(
            &Boundary,
            "Boundary",
            "[]",
            &["a cat here", "cat"],
        );
    }

    /// An empty match neither consumes input nor may be emitted twice, so it is
    /// the case most likely to duplicate or drop a byte.
    #[test]
    fn empty_matches_stream_the_same_bytes() {
        check::<_, <Empty as Pushable>::Pusher>(
            &Empty,
            "Empty",
            "E",
            &["", "x", "xx", "axb", "xxx"],
        );
    }

    /// Anchors decide against the end of the input, so on a stream they decide at
    /// `finish` — and a driver that flushed the tail before asking would emit the
    /// unreplaced text.
    #[test]
    fn anchored_patterns_stream_the_same_bytes() {
        check::<_, <StartAnchored as Pushable>::Pusher>(
            &StartAnchored,
            "Start",
            "S",
            &["abab", "xab", "ab"],
        );
        check::<_, <EndAnchored as Pushable>::Pusher>(
            &EndAnchored,
            "End",
            "E",
            &["abab", "abx", "ab"],
        );
    }

    /// `$1` has to expand against groups found in the window, and the window is
    /// not the haystack the caller passed.
    /// Long input with long match-free stretches, which is the only shape that
    /// makes the window slide repeatedly. The short haystacks above never reach
    /// the trim that advances the cursor past proven-dead bytes, and that advance
    /// is the flush this path depends on: without a long run of nothing, a driver
    /// that only flushed at matches would still pass.
    #[test]
    fn long_input_streams_the_same_bytes() {
        let mut rng = 0x2545_F491_4F6C_DD1Du64;
        let mut next = move || {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            rng
        };

        let filler = "the quick brown fox jumps over 13 lazy dogs; cat catalog ab abc ";
        let long: String = core::iter::repeat_n(filler, 12).collect();
        let gap = "-".repeat(600);
        let mixed = format!("2024-01-31{gap}x{long}{gap}2024-01-31 end{gap}");

        for hay in [long.as_str(), mixed.as_str()] {
            let want_replaced = Date.replace_all(hay, "<D>").into_owned();
            let want_fields: Vec<String> = Word.split(hay).map(alloc_string).collect();
            for _ in 0..25 {
                let mut cuts = Vec::new();
                let mut at = 0usize;
                while at < hay.len() {
                    at += 1 + (next() % 37) as usize;
                    if at < hay.len() && hay.is_char_boundary(at) {
                        cuts.push(at);
                    }
                }
                assert_eq!(
                    streamed_replace::<<Date as Pushable>::Pusher>(hay, &cuts, "<D>"),
                    want_replaced,
                    "long replace disagrees for cuts {:?}..",
                    &cuts[..cuts.len().min(6)]
                );
                assert_eq!(
                    streamed_split::<<Word as Pushable>::Pusher>(hay, &cuts),
                    want_fields,
                    "long split disagrees for cuts {:?}..",
                    &cuts[..cuts.len().min(6)]
                );
            }
        }
    }

    #[test]
    fn capture_templates_expand_the_same_over_a_stream() {
        check::<_, <Group as Pushable>::Pusher>(
            &Group,
            "Group",
            "$2/$1",
            &["01-31", "x01-31y", "01-31 02-28"],
        );
    }
}

/// The same, for byte haystacks: the output path is shared, but the character
/// stepping and the window's boundary arithmetic are not.
mod streaming_bytes {
    use regexity::{Fields, Push, Pushable, Regex, regex};

    use super::all_chunkings;

    regex!(SDate, r"\d{4}-\d{2}-\d{2}", bytes, push);
    regex!(SWord, r"[a-z]{1,4}", bytes, push);
    regex!(SEmpty, r"x{0,2}", bytes, push);
    regex!(SEnd, r"ab$", bytes, push);

    fn streamed_replace<P: Push<[u8]>>(hay: &[u8], cuts: &[usize], template: &[u8]) -> Vec<u8> {
        let mut p = P::default();
        let mut out = Vec::new();
        let mut rep = template;
        let mut prev = 0usize;
        for &c in cuts.iter().chain(core::iter::once(&hay.len())) {
            p.push_replace(&hay[prev..c], &mut rep, &mut out);
            prev = c;
        }
        p.finish_replace(&mut rep, &mut out);
        out
    }

    fn streamed_split<P: Push<[u8]>>(hay: &[u8], cuts: &[usize]) -> Vec<Vec<u8>> {
        let mut p = P::default();
        let mut out = Fields::<[u8]>::new();
        let mut prev = 0usize;
        for &c in cuts.iter().chain(core::iter::once(&hay.len())) {
            p.push_split(&hay[prev..c], &mut out);
            prev = c;
        }
        p.finish_split(&mut out);
        out.into_vec()
    }

    fn check<R: Regex<[u8]>, P: Push<[u8]>>(
        oracle: &R,
        name: &str,
        template: &[u8],
        haystacks: &[&[u8]],
    ) {
        for hay in haystacks {
            let want_replaced = oracle.replace_all(hay, template).into_owned();
            let want_fields: Vec<Vec<u8>> = oracle.split(hay).map(<[u8]>::to_vec).collect();
            for cuts in all_chunkings(hay.len()) {
                assert_eq!(
                    streamed_replace::<P>(hay, &cuts, template),
                    want_replaced,
                    "{name}: replacing {hay:?} cut at {cuts:?} disagrees with replace_all"
                );
                assert_eq!(
                    streamed_split::<P>(hay, &cuts),
                    want_fields,
                    "{name}: splitting {hay:?} cut at {cuts:?} disagrees with split"
                );
            }
        }
    }

    #[test]
    fn every_chunking_agrees_over_bytes() {
        check::<_, <SDate as Pushable<[u8]>>::Pusher>(
            &SDate,
            "SDate",
            b"<D>",
            &[b"2024-01-31", b"x2024-01-31y"],
        );
        check::<_, <SWord as Pushable<[u8]>>::Pusher>(
            &SWord,
            "SWord",
            b"-",
            &[b"abcdefg", b"a b cd", b"", b"z"],
        );
        check::<_, <SEmpty as Pushable<[u8]>>::Pusher>(
            &SEmpty,
            "SEmpty",
            b"E",
            &[b"", b"x", b"xx", b"axb"],
        );
        check::<_, <SEnd as Pushable<[u8]>>::Pusher>(
            &SEnd,
            "SEnd",
            b"E",
            &[b"abab", b"abx", b"ab"],
        );
        // Not valid UTF-8, so only a byte matcher can be pointed at it.
        check::<_, <SWord as Pushable<[u8]>>::Pusher>(
            &SWord,
            "SWord/raw",
            b"-",
            &[b"a\xffbc\xfe", b"\xff\xfe"],
        );
    }
}

/// The window is sized from the widest character the *pattern* can match, not
/// the widest character UTF-8 has. Two of these bounds would be four times
/// larger under a flat "assume every character is four bytes" conversion, and
/// `WINDOW` is documented as the matcher's entire memory footprint.
#[test]
fn bounds_come_from_the_patterns_own_character_widths() {
    fn bounds<T: Pushable>() -> (usize, usize, usize)
    where
        T::Pusher: Push<str>,
    {
        (
            <T::Pusher as Push<str>>::MAX_MATCH_LEN,
            <T::Pusher as Push<str>>::MAX_LOOKBEHIND,
            <T::Pusher as Push<str>>::WINDOW,
        )
    }

    // `[a-z]{1,4}` is four ASCII characters: four bytes, not sixteen.
    assert_eq!(bounds::<Word>().0, 4);
    // `[é€a]{1,3}` has a three-byte member, so it pays three bytes a character
    // -- but still not four.
    assert_eq!(bounds::<Unicode>().0, 9);
    // `a(?=bc)` consumes one character and *reads* two more. Counting only what
    // it consumes would retain one byte and lose the match at a block boundary.
    assert_eq!(bounds::<Lookahead>().0, 3);
    // `(?<=ab)c` consumes one and reads two to the left.
    assert_eq!(bounds::<Lookbehind>().1, 2);
    // The wide ASCII shapes are where the saving shows up in the footprint.
    assert!(
        bounds::<Word>().2 < 1100,
        "narrow ASCII window is {}",
        bounds::<Word>().2
    );
}
