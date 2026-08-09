//! Pattern parser: turns a regex string into a [`Node`](crate::ast::Node) tree.
//!
//! Hand-written recursive descent parser.
//! Precedence: alternation (`|`) < concatenation < quantifier < atom.

mod class;
mod cursor;
mod escape;
mod grammar;
mod groups;
mod parse_error;
mod parsed_regex;
mod prescan;
mod properties;
#[path = "parser.rs"]
mod state;
mod support;

#[cfg(test)]
mod coverage;
#[cfg(test)]
mod tests;

use parse_error::{PResult, dialect_hint};
use state::Parser;
use support::*;

pub(crate) use parse_error::ParseError;
pub(crate) use parsed_regex::ParsedRegex;
pub(crate) use state::{MAX_NESTING_DEPTH, parse_with};

#[cfg(test)]
pub(crate) use coverage::coverage_probe_helpers;
#[cfg(test)]
pub(crate) use state::parse;
