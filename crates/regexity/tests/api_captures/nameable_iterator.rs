//! `capture_names` returns a concrete, nameable, `Debug` type, not an
//! opaque `impl Trait`. The point is that callers can store it in a struct
//! field and name it in a signature.

use regexity::{CaptureNames, Regex, regex};

regex!(Kv, r"(?<key>\w+)=(?<val>\w+)");

/// Naming the type in a struct field is only possible for a concrete type.
struct Held<'a> {
    names: CaptureNames<'a>,
}

/// Naming it in a return type likewise.
fn names_of() -> CaptureNames<'static> {
    Kv.capture_names()
}

#[test]
fn capture_names_can_be_stored_as_a_concrete_debug_type() {
    let mut held = Held { names: names_of() };
    assert_eq!(held.names.len(), 3);
    assert_eq!(held.names.next(), Some(None));

    // `Debug` is derived, so it renders without panicking and mentions the type.
    let rendered = format!("{:?}", names_of());
    assert!(rendered.contains("CaptureNames"), "{rendered}");

    // Double-ended enumeration walks groups highest-index first.
    let back: Vec<_> = names_of().rev().collect();
    assert_eq!(back, vec![Some("val"), Some("key"), None]);
}
