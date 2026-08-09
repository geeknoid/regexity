//! Mutation guards for the public [`Regex::split`](regexity::Regex::split) iterator.

use regexity::{CaptureLocations, CaptureNames, Captures, Match, Regex};

struct CommaMatcher;

#[mutants::skip]
impl Regex for CommaMatcher {
    fn as_str(&self) -> &'static str {
        ","
    }

    fn captures_len(&self) -> usize {
        1
    }

    fn static_captures_len(&self) -> Option<usize> {
        Some(1)
    }

    fn capture_names(&self) -> CaptureNames<'_> {
        CaptureNames::from_slice(&[])
    }

    fn find_at<'h>(&self, haystack: &'h str, start: usize) -> Option<Match<'h>> {
        haystack[start..].find(',').map(|off| {
            let at = start + off;
            Match::new(haystack, at, at + 1)
        })
    }

    fn captures_at<'h>(&self, _haystack: &'h str, _start: usize) -> Option<Captures<'h>> {
        unimplemented!("not exercised by split")
    }

    fn captures_read_at<'h>(
        &self,
        _locs: &mut CaptureLocations,
        _haystack: &'h str,
        _start: usize,
    ) -> Option<Match<'h>> {
        unimplemented!("not exercised by split")
    }

    fn count(&self, _haystack: impl AsRef<str>) -> usize {
        unimplemented!("not exercised by split")
    }
}

#[test]
fn split_next_returns_concrete_pieces() {
    let re = CommaMatcher;
    let mut it = re.split("a,b,c");
    assert_eq!(it.next(), Some("a"));
    assert_eq!(it.next(), Some("b"));
    assert_eq!(it.next(), Some("c"));
    assert_eq!(it.next(), None);
}
