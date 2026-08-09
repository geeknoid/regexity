#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::unreadable_literal,
    clippy::too_long_first_doc_paragraph,
    clippy::missing_panics_doc,
    reason = "test/bench/example code"
)]
// Peak heap bytes for one search.
//
// `tests/allocation.rs` counts allocation *calls* and the bytes requested at
// fixed input sizes, which is the right instrument for the guarantee it holds --
// that pushing allocates nothing however long it runs. It cannot answer the
// other question, because it never varies the input length: what does a search
// cost in memory, and how does that cost grow?
//
// The allocation that grows is the memo table. `Memo::allocate` is
// `vec![0; stride * points]`, i.e. `points x ceil((len + 1) / 64)` words, zeroed
// eagerly, and it is taken on the ambiguous path -- the one an adversarial input
// steers into. For a 595 KB haystack and a few dozen memo points that is
// megabytes, allocated and memset before the search resumes, and until this file
// existed nothing measured it.
//
// Peak, not total: the total tells you how much was churned, and what an
// embedded or streaming user needs to know is the high-water mark. The counting
// allocator therefore tracks live bytes and remembers the maximum, which the
// cumulative counter in `tests/allocation.rs` cannot do because it never
// subtracts.
//
//     cargo bench --bench memory                  print the table
//     cargo bench --bench memory -- --check       compare against the baseline
//     cargo bench --bench memory -- --write       regenerate the baseline
//
// The numbers are exact rather than tolerant. Bytes requested by this crate are
// a property of the code, not of the machine, so unlike an instruction count
// there is nothing to smooth over -- and an exact pin is what makes a case like
// `nested/595k` legible: it is the memo table and almost nothing else.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::fmt::Write as _;
use std::path::Path;

use regexity::{Regex, regex};

thread_local! {
    /// Bytes this thread has allocated and not yet freed.
    ///
    /// Thread-local for the reason `tests/allocation.rs` gives at length: a
    /// global counter measures whatever else the process is doing. This harness
    /// is single-threaded, but the allocator is not, and a background thread in
    /// `std` would otherwise land in the number.
    ///
    /// `const`-initialised so the allocator can read it without the lazy
    /// initialisation itself allocating and recursing.
    static LIVE: Cell<usize> = const { Cell::new(0) };

    /// The largest value [`LIVE`] has held since the last reset.
    static PEAK: Cell<usize> = const { Cell::new(0) };
}

fn grew(size: usize) {
    let _ = LIVE.try_with(|live| {
        let now = live.get() + size;
        live.set(now);
        let _ = PEAK.try_with(|peak| {
            if now > peak.get() {
                peak.set(now);
            }
        });
    });
}

fn shrank(size: usize) {
    // Saturating because a block allocated before the counters were reset is
    // freed inside the measured region, and charging it there would drive the
    // live count negative. The peak is unaffected either way.
    let _ = LIVE.try_with(|live| live.set(live.get().saturating_sub(size)));
}

struct Counting;

// SAFETY: every method forwards to `System` with the same layout it was given,
// so the allocator contract is upheld by delegation. The counters are
// thread-local `Cell`s with no destructor and add no requirements of their own.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        grew(layout.size());
        // SAFETY: `layout` is forwarded unchanged from our caller, who owes
        // `System` exactly what it owes us.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        shrank(layout.size());
        // SAFETY: `ptr` came from `System.alloc` with this same `layout`.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        shrank(layout.size());
        grew(new_size);
        // SAFETY: `ptr`, `layout` and `new_size` are forwarded unchanged.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// Peak live bytes during `body`, having run it once first.
///
/// The warm-up run matters here for a reason particular to this crate: a
/// matcher's scanners are built behind a `OnceLock`, so the first search of a
/// pattern pays for them and every later one does not. Charging that to the
/// first haystack length in the table would make the smallest case look like the
/// most expensive.
fn peak<T>(mut body: impl FnMut() -> T) -> usize {
    drop(body());
    LIVE.with(|c| c.set(0));
    PEAK.with(|c| c.set(0));
    drop(body());
    PEAK.with(Cell::get)
}

// The ambiguous pattern, and the only case here that allocates a memo table.
//
// Sixteen ambiguity points is past `MEMO_THRESHOLD` (see
// `tests/regress_exponential_backtracking.rs`, which pins that boundary), so
// this spelling is compiled with a table. The haystack is a run of
// `aaaaaaax` blocks: seven `a`s can never fill sixteen slots, so every block
// fails, and it fails only after the engine has tried every split -- which is
// what blows the fuse and makes `Memo::allocate` run.
//
// Two details are load-bearing and were both found the hard way. `(?:a+)+b` --
// the textbook catastrophic backtracker -- allocates nothing, because the
// emitter collapses the nested `+` into a single loop and the result is not
// ambiguous by the time it is compiled. And a haystack of pure `a`s allocates
// nothing either, whatever the pattern: `x` is a required literal, so the
// prefilter rejects the whole haystack without the engine ever running. A case
// chosen for what it looks like rather than for what it compiles to and what it
// actually executes would have measured an empty search three times.
regex!(
    Nested,
    r"(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)x"
);

// The control. `[a-z]+` is unambiguous, so no memo table is ever allocated and
// the number must not move with the haystack beyond the haystack itself.
// Without it a table that grew with length would be indistinguishable from a
// harness that did.
regex!(Plain, r"[a-z]+");
regex!(RtlDense, r"(y)", right_to_left, dialect = DotNet);
regex!(RtlSparse, r"(the)", right_to_left, dialect = DotNet);

// Capture slots, the other dimension nothing varied. `NCAPS` is `total_slots`,
// so these are emitted with 2, 8, 20 and 40 groups over one fixed haystack: the
// question is whether the per-search slot array is a cost that scales.
regex!(Caps2, r"^(\w+) (\w+)$");
regex!(Caps8, r"^(\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+)$");
regex!(
    Caps20,
    r"^(\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+)$"
);
regex!(
    Caps40,
    r"^(\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+) (\w+)$"
);

/// One measurement: a name and the search to price.
struct Case {
    name: &'static str,
    run: fn() -> usize,
}

/// `n` words, space-separated, which is what an `n`-group pattern above matches.
fn words(n: usize) -> String {
    let mut s = String::new();
    for i in 0..n {
        if i > 0 {
            s.push(' ');
        }
        let _ = write!(s, "w{i}");
    }
    s
}

/// The three lengths the memo table is priced at, and what the item asked for:
/// 1 KB, 64 KB and the 595 KB of the `sherlock` corpus, so the curve in `len` is
/// three points rather than an assertion about a slope nobody measured.
const LENGTHS: [(&str, usize); 3] = [("1k", 1024), ("64k", 64 * 1024), ("595k", 595 * 1024)];

/// A haystack of `len` bytes made of failing `aaaaaaax` blocks.
///
/// Built into an exactly sized buffer rather than by `repeat` and slice, so the
/// haystack contributes `len` bytes and not a byte more. Two live copies of a
/// 595 KB string would be the largest number in the table and would have
/// nothing to do with searching.
fn blocks(len: usize) -> String {
    let mut s = String::with_capacity(len);
    while s.len() < len {
        s.push_str(&"aaaaaaax"[..(len - s.len()).min(8)]);
    }
    s
}

fn nested(len: usize) -> usize {
    let hay = blocks(len);
    usize::from(Nested.is_match(&hay))
}

fn plain(len: usize) -> usize {
    let hay = blocks(len);
    usize::from(Plain.is_match(&hay))
}

fn rtl_hay(len: usize, dense: bool) -> String {
    if dense {
        return "y".repeat(len);
    }
    let seed = include_str!("sherlock.txt");
    let mut end = len.min(seed.len());
    while !seed.is_char_boundary(end) {
        end -= 1;
    }
    let mut out = String::with_capacity(end);
    out.push_str(&seed[..end]);
    out
}

fn rtl_find(len: usize, dense: bool) -> usize {
    let hay = rtl_hay(len, dense);
    if dense {
        RtlDense.find_iter(&hay).count()
    } else {
        RtlSparse.find_iter(&hay).count()
    }
}

fn rtl_captures(len: usize, dense: bool) -> usize {
    let hay = rtl_hay(len, dense);
    if dense {
        RtlDense.captures_iter(&hay).count()
    } else {
        RtlSparse.captures_iter(&hay).count()
    }
}

fn rtl_replace(len: usize, dense: bool) -> usize {
    let hay = rtl_hay(len, dense);
    if dense {
        RtlDense.replace_all(&hay, "<>").len()
    } else {
        RtlSparse.replace_all(&hay, "<>").len()
    }
}

static CASES: &[Case] = &[
    Case {
        name: "nested/1k",
        run: || nested(LENGTHS[0].1),
    },
    Case {
        name: "nested/64k",
        run: || nested(LENGTHS[1].1),
    },
    Case {
        name: "nested/595k",
        run: || nested(LENGTHS[2].1),
    },
    Case {
        name: "plain/1k",
        run: || plain(LENGTHS[0].1),
    },
    Case {
        name: "plain/64k",
        run: || plain(LENGTHS[1].1),
    },
    Case {
        name: "plain/595k",
        run: || plain(LENGTHS[2].1),
    },
    Case {
        name: "caps/2",
        run: || usize::from(Caps2.captures(&words(2)).is_some()),
    },
    Case {
        name: "caps/8",
        run: || usize::from(Caps8.captures(&words(8)).is_some()),
    },
    Case {
        name: "caps/20",
        run: || usize::from(Caps20.captures(&words(20)).is_some()),
    },
    Case {
        name: "caps/40",
        run: || usize::from(Caps40.captures(&words(40)).is_some()),
    },
    Case {
        name: "rtl/find-dense-1k",
        run: || rtl_find(1024, true),
    },
    Case {
        name: "rtl/find-dense-64k",
        run: || rtl_find(64 * 1024, true),
    },
    Case {
        name: "rtl/find-sparse-1k",
        run: || rtl_find(1024, false),
    },
    Case {
        name: "rtl/find-sparse-64k",
        run: || rtl_find(64 * 1024, false),
    },
    Case {
        name: "rtl/caps-dense-1k",
        run: || rtl_captures(1024, true),
    },
    Case {
        name: "rtl/caps-dense-64k",
        run: || rtl_captures(64 * 1024, true),
    },
    Case {
        name: "rtl/caps-sparse-1k",
        run: || rtl_captures(1024, false),
    },
    Case {
        name: "rtl/caps-sparse-64k",
        run: || rtl_captures(64 * 1024, false),
    },
    Case {
        name: "rtl/replace-dense-1k",
        run: || rtl_replace(1024, true),
    },
    Case {
        name: "rtl/replace-dense-64k",
        run: || rtl_replace(64 * 1024, true),
    },
    Case {
        name: "rtl/replace-sparse-1k",
        run: || rtl_replace(1024, false),
    },
    Case {
        name: "rtl/replace-sparse-64k",
        run: || rtl_replace(64 * 1024, false),
    },
];

/// Anchored at the manifest rather than the working directory, so that the
/// nightly job can invoke this from the workspace root and a developer can
/// invoke it from anywhere.
const BASELINE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/benches/memory_baseline.txt");

fn measure_all() -> Vec<(&'static str, usize)> {
    CASES
        .iter()
        .map(|c| {
            // The haystack is built inside the measured closure on purpose: it
            // is charged to every case equally, and hoisting it out would leave
            // the 595 KB cases looking cheaper than the 1 KB ones by exactly the
            // amount that matters least.
            let bytes = peak(c.run);
            (c.name, bytes)
        })
        .collect()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = args.iter().find(|a| a.starts_with("--")).cloned();
    let rows = measure_all();

    match mode.as_deref() {
        Some("--write") => {
            let mut out = String::from("# Peak live heap bytes for one search.\n");
            out.push_str("# Regenerate with cargo bench --bench memory -- --write.\n");
            for (name, bytes) in &rows {
                let _ = writeln!(out, "{name}\t{bytes}");
            }
            std::fs::write(BASELINE, out).expect("write baseline");
            println!("wrote {BASELINE} ({} cases)", rows.len());
        }
        Some("--check") => {
            let text = std::fs::read_to_string(Path::new(BASELINE))
                .unwrap_or_else(|e| panic!("{BASELINE}: {e}"));
            let mut bad = 0;
            for (name, bytes) in &rows {
                let want = text
                    .lines()
                    .filter(|l| !l.starts_with('#'))
                    .find_map(|l| l.split_once('\t').filter(|(n, _)| n == name))
                    .map(|(_, v)| v.trim().parse::<usize>().expect("baseline number"));
                match want {
                    Some(w) if w == *bytes => println!("{name}\t{bytes}\tok"),
                    Some(w) => {
                        println!("{name}\t{bytes}\twanted {w}");
                        bad += 1;
                    }
                    None => {
                        println!("{name}\t{bytes}\tnot in the baseline");
                        bad += 1;
                    }
                }
            }
            if bad > 0 {
                eprintln!(
                    "{bad} case(s) moved. Peak search memory is exact, so this is a real change: \
                     regenerate with --write in the same commit and say why."
                );
                std::process::exit(1);
            }
        }
        // Criterion's own flags reach this binary when it runs under `cargo
        // bench`; `--test` is the smoke run the nightly job uses, and anything
        // else falls through to the table, which is the useful default.
        _ => {
            println!("{:<16}{:>14}", "CASE", "PEAK BYTES");
            for (name, bytes) in &rows {
                println!("{name:<16}{bytes:>14}");
            }
        }
    }
}
