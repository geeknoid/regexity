//! Hold the allocation guarantees to account.
//!
//! [`Push`] documents that "no part of pushing allocates: the window is an
//! inline array and matches are reported by reference into it", and that memory
//! "does not grow with the input however long it runs, and does not depend on
//! how large the pushed blocks are". Those are the properties that make the
//! pushing surface usable from an interrupt handler, and until this file existed
//! nothing checked them: a `Vec` added to a pusher's state would have been
//! caught by no test in the workspace.
//!
//! The instrument is a global allocator that counts. It wraps the system
//! allocator rather than replacing it, so behaviour is unchanged and only the
//! bookkeeping is added.

use std::io;
use std::io::Read;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use regexity::{Push, Pushable, Regex, RegexSet, regex, regex_set};

thread_local! {
    /// Allocation calls made *by this thread* since the counter was reset.
    ///
    /// Thread-local rather than global, and not for tidiness: `cargo test` runs
    /// these tests concurrently, and a global counter would be incremented by
    /// every other test thread's allocations. A first version of this file used
    /// one and every assertion failed with a small nonzero count -- an
    /// instrument measuring the harness rather than the code.
    ///
    /// `const`-initialised so the allocator can read it without the lazy
    /// initialisation itself allocating and recursing.
    static ALLOCS: Cell<usize> = const { Cell::new(0) };

    /// Bytes requested by this thread since the counter was reset.
    static BYTES: Cell<usize> = const { Cell::new(0) };
}

fn record(size: usize) {
    // `try_with` because TLS may already be destroyed during thread teardown,
    // where an allocation is still legal and simply goes uncounted.
    let _ = ALLOCS.try_with(|c| c.set(c.get() + 1));
    let _ = BYTES.try_with(|c| c.set(c.get() + size));
}

struct Counting;

// SAFETY: every method forwards to `System` with the same layout it was given,
// so the allocator contract is upheld by delegation. The counters are
// thread-local `Cell`s with no destructor and add no requirements of their own.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record(layout.size());
        // SAFETY: `layout` is forwarded unchanged from our caller, who owes
        // `System` exactly what it owes us.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: `ptr` came from `System.alloc` with this same `layout`.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        record(new_size);
        // SAFETY: `ptr`, `layout` and `new_size` are forwarded unchanged.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// Run `body` twice and report how many times this thread allocated, and how
/// many bytes, on the second run.
///
/// Two runs, not one, because the first allocation on a fresh thread includes a
/// one-time lazy initialisation somewhere in std -- one byte, in practice --
/// that belongs to neither the pusher nor the caller. It is *per thread*, so
/// with `cargo test`'s thread pool it surfaces in whichever test happens to run
/// first, which is exactly the shape of a flaky assertion. Discarding a warm-up
/// run removes it and weakens nothing: the guarantee under test is that cost
/// does not scale with matches, bytes or blocks, and any per-call, per-match or
/// per-byte allocation is still counted in full on the second run.
///
/// `body` must therefore be idempotent -- it should construct whatever state it
/// needs itself rather than mutating state that outlives it.
///
/// Nothing inside `body` may format, print or grow a collection unless that is
/// the thing being measured -- the counter cannot tell the difference. Tests
/// below therefore accumulate into a plain `usize` and assert afterwards.
fn measure<T>(mut body: impl FnMut() -> T) -> (usize, usize, T) {
    drop(body());
    ALLOCS.with(|c| c.set(0));
    BYTES.with(|c| c.set(0));
    let out = body();
    (ALLOCS.with(Cell::get), BYTES.with(Cell::get), out)
}

regex!(Date, r"\d{4}-\d{2}-\d{2}", push);
regex!(Word, r"[a-z]{1,16}", push);

#[test]
fn pushing_never_allocates() {
    let blocks = ["on 2024-0", "1-15 and 19", "99-12-31 done"];

    let (allocs, bytes, found) = measure(|| {
        let mut pusher = Date::pusher();
        let mut found = 0;
        for block in blocks {
            pusher.push(block, |_| found += 1);
        }
        pusher.finish(|_| found += 1);
        found
    });

    assert_eq!(found, 2, "the workload must actually match something");
    assert_eq!(
        allocs, 0,
        "pushing allocated {allocs} time(s) for {bytes} bytes, but `Push` \
         documents that no part of pushing allocates"
    );
}

#[test]
fn constructing_a_pusher_never_allocates() {
    let (allocs, _, _pusher) = measure(Date::pusher);
    assert_eq!(
        allocs, 0,
        "`pusher()` allocated: the window is documented as an inline array"
    );
}

#[test]
fn push_memory_does_not_grow_with_the_input() {
    // The bounded-memory claim is about the input being unbounded, so the only
    // honest check is that a long run costs exactly what a short one does.
    // Comparing two lengths -- rather than asserting zero -- would still pass if
    // the pusher allocated a constant amount up front, which is why this test
    // and `pushing_never_allocates` are both here.
    let short = "alpha beta ".repeat(4);
    let long = "alpha beta ".repeat(40_000);

    let (short_allocs, _, short_found) = measure(|| {
        let mut p = Word::pusher();
        let mut n = 0;
        p.push(&short, |_| n += 1);
        p.finish(|_| n += 1);
        n
    });

    let (long_allocs, long_bytes, long_found) = measure(|| {
        let mut q = Word::pusher();
        let mut n = 0;
        q.push(&long, |_| n += 1);
        q.finish(|_| n += 1);
        n
    });

    assert_eq!(short_found, 8);
    assert_eq!(long_found, 80_000, "the long run must do 10,000x the work");
    // Both arms make exactly one `push` call, so the equality below cannot by
    // itself see a constant per-push allocation -- sabotage confirmed that. The
    // floor is what makes this test able to fail on its own.
    assert_eq!(short_allocs, 0, "pushing allocated at all");
    assert_eq!(
        long_allocs, short_allocs,
        "a 10,000x longer input allocated {long_allocs} time(s) ({long_bytes} \
         bytes) against {short_allocs} for the short one, so memory grows with \
         the input"
    );
}

#[test]
fn push_memory_does_not_depend_on_block_size() {
    // Same total input, delivered in blocks three orders of magnitude apart.
    let text = "alpha beta ".repeat(20_000);

    let count_in_blocks = |size: usize| {
        let (allocs, _, found) = measure(|| {
            let mut p = Word::pusher();
            let mut n = 0;
            let mut at = 0;
            while at < text.len() {
                let end = (at + size).min(text.len());
                p.push(&text[at..end], |_| n += 1);
                at = end;
            }
            p.finish(|_| n += 1);
            n
        });
        (allocs, found)
    };

    let (tiny_allocs, tiny_found) = count_in_blocks(1);
    let (huge_allocs, huge_found) = count_in_blocks(64 * 1024);

    assert_eq!(
        tiny_found, huge_found,
        "block size changed the answer, not just the allocation count"
    );
    assert_eq!(tiny_allocs, 0);
    assert_eq!(
        huge_allocs, tiny_allocs,
        "a 65,536x larger block changed the allocation count"
    );
}

#[test]
fn searching_a_whole_haystack_never_allocates() {
    // The non-streaming surface makes the same promise implicitly: a matcher is
    // a unit struct and the search is a loop over borrowed bytes.
    let haystack = "on 2024-01-15 and 1999-12-31 done".repeat(500);

    let (allocs, bytes, found) = measure(|| Date.find_iter(&haystack).count());

    assert_eq!(found, 1000);
    assert_eq!(
        allocs, 0,
        "`find_iter` allocated {allocs} time(s) for {bytes} bytes"
    );
    assert_eq!(
        measure(|| Date.is_match(&haystack)).0,
        0,
        "`is_match` allocated"
    );
    assert_eq!(
        measure(|| Date.captures(&haystack).is_some()).0,
        0,
        "`captures` allocated"
    );
}

#[test]
fn replacing_into_a_reserved_string_never_allocates() {
    // `Regex::replace_all` returns owned data and so must allocate; the
    // streaming form writes into a caller-supplied sink and must not. With
    // capacity reserved up front, a correct implementation writes into it and
    // never grows, however many matches it replaces.
    let haystack = "on 2024-01-15 and 1999-12-31 done".repeat(200);
    let mut out = String::with_capacity(haystack.len() * 2);

    let (allocs, _, ()) = measure(|| {
        out.clear();
        let mut pusher = Date::pusher();
        pusher.push_replace(&haystack, &mut "<date>", &mut out);
        pusher.finish_replace(&mut "<date>", &mut out);
    });

    assert_eq!(
        out.matches("<date>").count(),
        400,
        "the replacement must actually have happened"
    );
    assert_eq!(
        allocs, 0,
        "replacing 400 matches into a pre-reserved `String` allocated \
         {allocs} time(s), so cost scales with the match count"
    );
}

regex!(DenseDelimiter, r" ", push);
regex!(SparseDelimiter, r"Sherlock", push);

struct Chunked<'a> {
    bytes: &'a [u8],
    at: usize,
    chunk: usize,
}

impl Read for Chunked<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = buf
            .len()
            .min(self.chunk)
            .min(self.bytes.len().saturating_sub(self.at));
        buf[..n].copy_from_slice(&self.bytes[self.at..self.at + n]);
        self.at += n;
        Ok(n)
    }
}

#[test]
#[expect(
    clippy::type_complexity,
    reason = "the test matrix records optional match spans and their capture or callback data explicitly"
)]
fn streaming_split_has_no_per_block_or_per_match_allocations() {
    let text = "Sherlock Holmes and Watson walked through Baker Street. ".repeat(2_000);
    let mut out = String::with_capacity(text.len());

    let cases: [(&str, fn(usize, &str, &mut String)); 2] = [
        ("dense", |block: usize, text: &str, out: &mut String| {
            let mut p = DenseDelimiter::pusher();
            let mut at = 0;
            while at < text.len() {
                let end = (at + block).min(text.len());
                p.push_split(&text[at..end], out);
                at = end;
            }
            p.finish_split(out);
        }),
        ("sparse", |block: usize, text: &str, out: &mut String| {
            let mut p = SparseDelimiter::pusher();
            let mut at = 0;
            while at < text.len() {
                let end = (at + block).min(text.len());
                p.push_split(&text[at..end], out);
                at = end;
            }
            p.finish_split(out);
        }),
    ];
    for (label, run) in cases {
        for block in [4 * 1024, 64 * 1024] {
            let (allocs, bytes, ()) = measure(|| {
                out.clear();
                run(block, &text, &mut out);
            });
            assert!(!out.is_empty(), "{label}/{block} produced no fields");
            assert_eq!(
                allocs, 0,
                "push_split {label}/{block} allocated {allocs} time(s) for {bytes} bytes"
            );
        }
    }
}

#[test]
#[expect(
    clippy::type_complexity,
    reason = "the test matrix records optional match spans and their capture or callback data explicitly"
)]
fn io_split_allocates_only_its_fixed_read_buffer() {
    let text = "Sherlock Holmes and Watson walked through Baker Street. ".repeat(2_000);

    let cases: [(&str, fn(usize, &str) -> u64); 2] = [
        ("dense", |chunk: usize, text: &str| {
            regexity::io::split(
                &mut DenseDelimiter::pusher(),
                Chunked {
                    bytes: text.as_bytes(),
                    at: 0,
                    chunk,
                },
                io::sink(),
            )
            .expect("test fixture must compile or produce the expected match")
        }),
        ("sparse", |chunk: usize, text: &str| {
            regexity::io::split(
                &mut SparseDelimiter::pusher(),
                Chunked {
                    bytes: text.as_bytes(),
                    at: 0,
                    chunk,
                },
                io::sink(),
            )
            .expect("test fixture must compile or produce the expected match")
        }),
    ];
    for (label, run) in cases {
        for chunk in [4 * 1024, 64 * 1024] {
            let (allocs, bytes, written) = measure(|| run(chunk, &text));
            assert!(written > 0, "{label}/{chunk} produced no fields");
            assert_eq!(
                allocs, 1,
                "io::split {label}/{chunk} made {allocs} allocations ({bytes} bytes); \
                 only its fixed read buffer is expected"
            );
        }
    }
}

regex!(DateParts, r"(\d{4})-(\d{2})-(\d{2})", push);

#[test]
fn io_replace_all_compiles_template_once_per_stream() {
    let text = "🦀 on 2024-01-15 and 1999-12-31 done. ".repeat(3_000);
    let expected = DateParts.replace_all(&text, "[$2/$3/$1]");
    let mut small_out = Vec::with_capacity(expected.len());
    let mut large_out = Vec::with_capacity(expected.len());

    let (small_allocs, small_bytes, _) = measure(|| {
        small_out.clear();
        regexity::io::replace_all(
            &mut DateParts::pusher(),
            Chunked {
                bytes: text.as_bytes(),
                at: 0,
                chunk: 4 * 1024,
            },
            &mut small_out,
            "[$2/$3/$1]",
        )
        .expect("streaming replace_all must succeed")
    });
    let (large_allocs, large_bytes, _) = measure(|| {
        large_out.clear();
        regexity::io::replace_all(
            &mut DateParts::pusher(),
            Chunked {
                bytes: text.as_bytes(),
                at: 0,
                chunk: 64 * 1024,
            },
            &mut large_out,
            "[$2/$3/$1]",
        )
        .expect("streaming replace_all must succeed")
    });

    assert_eq!(small_out, expected.as_bytes());
    assert_eq!(large_out, expected.as_bytes());
    assert_eq!(
        small_allocs, large_allocs,
        "io::replace_all allocated {small_allocs} time(s) ({small_bytes} bytes) on 4 KiB reads \
         versus {large_allocs} ({large_bytes} bytes) on 64 KiB reads; template compilation must \
         not scale with block count"
    );
    assert!(
        small_allocs <= 4,
        "io::replace_all made {small_allocs} allocations ({small_bytes} bytes); \
         expected only the fixed read buffer and one compiled template"
    );
}

regex!(Word2, r"[a-z]{1,16}");

#[test]
fn replace_all_does_not_allocate_per_match() {
    // Forward replacement must stream matches rather than allocate per match.
    // The output buffer and replacer can allocate, but their cost must not grow
    // with match count. Compare workloads that differ by 100x in matches.
    let few = "alpha beta ".repeat(20);
    let many = "alpha beta ".repeat(2_000);

    let (few_allocs, _, few_out) = measure(|| Word2.replace_all(&few, "<>").len());
    let (many_allocs, many_bytes, many_out) = measure(|| Word2.replace_all(&many, "<>").len());

    assert!(few_out > 0 && many_out > 0);
    assert_eq!(
        many_out,
        few_out * 100,
        "the long arm must do 100x the work"
    );
    assert_eq!(
        many_allocs, few_allocs,
        "replacing 4,000 matches allocated {many_allocs} time(s) ({many_bytes} \
         bytes) against {few_allocs} for 40, so cost scales with match count"
    );
    assert!(
        many_allocs <= 2,
        "{many_allocs} allocations for one replacement; the output buffer is \
         reserved once against haystack length and should not be regrown"
    );
}

regex!(Parts, r"(?<y>\d{4})-(\d{2})-(\d{2})");

#[test]
fn capture_locations_reuse_never_allocates() {
    // CaptureLocations shares inline-up-to-eight storage with Captures.
    // A four-group pattern must allocate neither when creating the reusable
    // buffer nor when filling it.
    let text = "on 2024-01-15 and 1999-12-31 done";

    let (create_allocs, create_bytes, mut locs) = measure(|| Parts.capture_locations());
    assert_eq!(
        create_allocs, 0,
        "creating a 4-group capture buffer allocated {create_allocs} time(s) \
         ({create_bytes} bytes); four groups fit inline"
    );

    let (fill_allocs, fill_bytes, found) = measure(|| {
        let mut n = 0;
        for _ in 0..1_000 {
            if Parts.captures_read(&mut locs, text).is_some() {
                n += 1;
            }
        }
        n
    });
    assert_eq!(found, 1_000, "every iteration must actually match");
    assert_eq!(
        locs.get(0),
        Some((3, 13)),
        "the buffer must hold the overall match"
    );
    assert_eq!(locs.get(3), Some((11, 13)), "and every group after it");
    assert_eq!(
        fill_allocs, 0,
        "filling a reused capture buffer 1,000 times allocated {fill_allocs} \
         time(s) ({fill_bytes} bytes); reuse must be allocation-free"
    );
}

regex_set!(
    Routes,
    [
        r"^GET /users",
        r"^POST /users",
        r"^GET /health",
        r"^DELETE /"
    ]
);

#[test]
fn set_matches_never_allocates() {
    // SetMatches stores one bit per pattern inline. Neither matches() nor
    // is_match() can allocate for this small routing set.
    let hit = "GET /users/42";
    let miss = "PATCH /nothing";

    let (allocs, bytes, matched) = measure(|| {
        let mut n = 0;
        for _ in 0..1_000 {
            let m = Routes.matches(hit);
            n += m.iter().count();
            assert!(!Routes.matches(miss).matched_any());
            assert!(Routes.is_match(hit));
        }
        n
    });
    assert_eq!(matched, 1_000, "the hit must match exactly one route");
    assert_eq!(
        allocs, 0,
        "3,000 set queries allocated {allocs} time(s) ({bytes} bytes); the \
         match bits for a four-pattern set fit in one inline word"
    );
}

regex_set!(Words, [r"foo", r"bar\d", r"baz"]);

#[test]
fn a_prefiltered_set_query_never_allocates() {
    // The set prefilter's per-pattern presence pass is the *other* bitset a
    // `matches()` call builds, and it was still a `Vec<bool>`: one allocation
    // per query, made and freed inside the call, on exactly the routing
    // primitive whose result bits had already been moved inline for that reason.
    // Both are now `PatternBits`.
    //
    // This set must use the prefilter to be worth anything: two pure literals
    // and one leading-literal pattern, all unanchored.
    let hit = "a foo and a bar7 here";
    let miss = "nothing of interest";

    let (allocs, bytes, matched) = measure(|| {
        let mut n = 0;
        for _ in 0..1_000 {
            n += Words.matches(hit).iter().count();
            assert!(!Words.matches(miss).matched_any());
            assert!(Words.is_match(hit));
        }
        n
    });
    assert_eq!(matched, 2_000, "`foo` and `bar7` match, `baz` does not");
    assert_eq!(
        allocs, 0,
        "3,000 prefiltered set queries allocated {allocs} time(s) ({bytes} \
         bytes); the presence bits for a three-pattern set fit in one inline word"
    );
}

/// Count allocation calls on this thread without discarding cold initialization.
fn allocation_calls_once(body: impl FnOnce()) -> usize {
    ALLOCS.with(|counter| counter.set(0));
    body();
    ALLOCS.with(Cell::get)
}

#[path = "api_allocation/streaming_initialization.rs"]
mod streaming_initialization;
