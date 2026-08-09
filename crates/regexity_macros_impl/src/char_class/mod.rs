//! Character-class model with inclusive code-point ranges, built-ins, negation,
//! and set operations (`[a-z&&[^aeiou]]`, `[a-z--[aeiou]]`, .NET's `[a-z-[aeiou]]`).

#[path = "char_class.rs"]
mod class;
mod folding;
mod membership;

#[cfg(test)]
mod tests;

pub(crate) use class::{Builtin, CharClass, ClassItem, SetOp};
pub(crate) use folding::{case_variants, extend_folded_ranges};
pub(crate) use membership::{boolean_property_method, builtin_contains};

#[cfg(test)]
pub(crate) use folding::ascii_case_variants;
