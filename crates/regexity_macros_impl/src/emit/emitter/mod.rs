//! The core node emitter: one Rust function per regex node, tail-calling the
//! statically known continuation of that node on success.

mod char_access;
mod class_test;
mod composites;
mod conditionals;
mod leaves;
mod loops;
#[path = "emitter.rs"]
mod state;
mod subroutine;

pub(in crate::emit) use class_test::is_unicode_letter_class;
/// Re-exported for the unit tests in `emit::tests::analysis`, which pin what
/// the first-byte classifier will and will not commit to.
#[cfg(test)]
pub(in crate::emit) use composites::branch_first_bytes;
pub(in crate::emit) use composites::branch_literal_prefix_bytes;
pub(in crate::emit) use state::{BackwardSuffix, CaptureLayout, CaptureSlot, Dir, Emitter};
pub(in crate::emit) use subroutine::{
    MATCH_START_SLOT_U32, collect_subroutines, has_match_start_reset,
};
