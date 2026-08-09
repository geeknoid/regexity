//! Literal and literal-set scanners used as prefilters and as whole matchers.

mod ci_literal_set;
mod literal_set;
mod prefilter;
mod set_prefilter;
mod substring;

pub use ci_literal_set::CiLiteralSet;
pub use literal_set::LiteralSet;
pub use prefilter::Prefilter;
pub use set_prefilter::SetPrefilter;
pub use substring::{Substring, contains_byte, scan_back_to, scan_to};
