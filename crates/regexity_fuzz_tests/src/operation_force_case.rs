use crate::{PushSnap, Snap};
/// One genuinely forced operation/backend pair from the P11 acceptance matrix.
pub struct OperationForceCase {
    pub operation: &'static str,
    pub backend: &'static str,
    pub pattern: &'static str,
    pub eval: fn(&str) -> Snap,
    pub push_eval: Option<fn(&str) -> PushSnap>,
}

/// One structurally ineligible operation/backend pair from the P11 matrix.
pub struct OperationForceDecline {
    pub operation: &'static str,
    pub backend: &'static str,
    pub reason: &'static str,
}
