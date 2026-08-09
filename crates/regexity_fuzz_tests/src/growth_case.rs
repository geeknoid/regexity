/// A forced backend case reduced to the single operation T2 times.
pub struct GrowthCase {
    pub pattern: &'static str,
    pub eval: fn(&str) -> bool,
    pub forced_backend: &'static str,
    pub complexity_bound: &'static str,
    pub per_byte_bound_proven: bool,
}
