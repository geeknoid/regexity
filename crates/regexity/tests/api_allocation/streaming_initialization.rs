//! Cold initialization, repeated pushes, and the allocation counter.

use super::allocation_calls_once as allocations;
use regexity::{Push, Pushable, regex};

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
    let n = allocations(|| v = (0..1024u32).map(|i| i.to_le_bytes()[0]).collect());
    assert_eq!(v.len(), 1024);
    assert!(
        n > 0,
        "the allocator hook never fired, so the no-alloc tests prove nothing"
    );
}
