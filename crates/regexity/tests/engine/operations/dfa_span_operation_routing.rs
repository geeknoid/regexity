//! Routing witnesses distinguish equivalent raw and public operation callbacks.

#![allow(
    missing_docs,
    dead_code,
    reason = "instrumented generated-module fixture"
)]

use regexity::Regex;

#[derive(Debug)]
struct Routed;

mod driver {
    use std::cell::Cell;

    pub(super) const PATTERN: &str = "x";
    pub(super) const NGROUPS: usize = 1;
    pub(super) const STATIC_NGROUPS: Option<usize> = Some(1);
    pub(super) const CAPTURE_NAMES: &[Option<&str>] = &[None];
    pub(super) const MIN_LEN: usize = 1;

    thread_local! {
        static CALLS: Cell<[usize; 5]> = const { Cell::new([0; 5]) };
    }

    fn record(index: usize) {
        CALLS.with(|calls| {
            let mut counts = calls.get();
            counts[index] += 1;
            calls.set(counts);
        });
    }

    pub(super) fn reset() {
        CALLS.with(|calls| calls.set([0; 5]));
    }

    pub(super) fn calls() -> [usize; 5] {
        CALLS.with(Cell::get)
    }

    fn span(bytes: &[u8], from: usize) -> Option<(usize, usize)> {
        let start = bytes.get(from..)?.iter().position(|&byte| byte == b'x')? + from;
        Some((start, start + 1))
    }

    pub(super) fn run_span_from(bytes: &[u8], from: usize) -> Option<(usize, usize)> {
        record(0);
        span(bytes, from)
    }

    pub(super) fn run_captures_from(
        bytes: &[u8],
        from: usize,
    ) -> Option<(usize, usize, regexity::_private::Caps<0>)> {
        record(1);
        span(bytes, from).map(|(start, end)| (start, end, []))
    }

    pub(super) fn run_span_from_unfiltered(bytes: &[u8], from: usize) -> Option<(usize, usize)> {
        record(2);
        span(bytes, from)
    }

    pub(super) fn run_from(
        bytes: &[u8],
        from: usize,
    ) -> Option<(usize, usize, regexity::_private::Caps<0>)> {
        record(3);
        span(bytes, from).map(|(start, end)| (start, end, []))
    }

    pub(super) fn count(bytes: &[u8]) -> usize {
        record(4);
        regexity::_private::count_spans(bytes, true, MIN_LEN, run_span_from_unfiltered)
    }
}

regexity::impl_regex!(@ltr_span_operations Routed, driver, str, true);

#[test]
fn span_sum_bypasses_public_candidate_and_capture_callbacks() {
    driver::reset();
    assert_eq!(Routed.count_span_bytes("\u{e9}x\u{1f980}xx!"), 3);
    let [public_span, public_capture, raw_span, raw_capture, count] = driver::calls();
    assert_eq!(
        (public_span, public_capture, raw_capture, count),
        (0, 0, 0, 0)
    );
    assert!(raw_span >= 3);
}

#[test]
fn count_uses_dedicated_count_entry_and_raw_span_driver() {
    driver::reset();
    assert_eq!(Routed.count("\u{e9}x\u{1f980}xx!"), 3);
    let [public_span, public_capture, raw_span, raw_capture, count] = driver::calls();
    assert_eq!(
        (public_span, public_capture, raw_capture, count),
        (0, 0, 0, 1)
    );
    assert!(raw_span >= 3);
}

#[test]
fn public_capture_apis_do_not_reenter_the_raw_capture_driver() {
    driver::reset();
    let text = "\u{e9}x\u{1f980}xx!";
    assert_eq!(
        Routed
            .captures(text)
            .expect("capture")
            .get(0)
            .expect("group zero")
            .start(),
        2
    );
    let mut locations = Routed.capture_locations();
    assert_eq!(
        Routed
            .captures_read_at(&mut locations, text, 3)
            .map(|m| (m.start(), m.end())),
        Some((7, 8))
    );
    assert_eq!(locations.get(0), Some((7, 8)));
    assert_eq!(Routed.captures_iter(text).count(), 3);
    let [public_span, public_capture, raw_span, raw_capture, count] = driver::calls();
    assert_eq!((public_span, raw_span, raw_capture, count), (0, 0, 0, 0));
    assert!(public_capture >= 5);
}
