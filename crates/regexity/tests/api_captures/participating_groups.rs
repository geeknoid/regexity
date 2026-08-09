#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    reason = "integration test"
)]

use regexity::Regex;

regexity::regex! {CaptureParticipation, r"(a)(b)?|c"}

#[test]
fn participating_len_tracks_reused_capture_locations() {
    let mut locations = CaptureParticipation.capture_locations();
    assert_eq!(locations.participating_len(), 0);

    let input = "ab c a";
    let first = CaptureParticipation
        .captures_read_at(&mut locations, input, 0)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(first.range(), 0..2);
    assert_eq!(locations.participating_len(), 3);

    let second = CaptureParticipation
        .captures_read_at(&mut locations, input, 2)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(second.range(), 3..4);
    assert_eq!(locations.participating_len(), 1);

    let third = CaptureParticipation
        .captures_read_at(&mut locations, input, 4)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(third.range(), 5..6);
    assert_eq!(locations.participating_len(), 2);
}
