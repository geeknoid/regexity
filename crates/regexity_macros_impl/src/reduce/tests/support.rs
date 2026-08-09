//! Shared helpers for the reduction unit tests.

use crate::ast::Node;
use crate::char_class::{Builtin, CharClass};
use crate::dir::Dir;
use crate::reduce::driver::*;

pub(super) fn set_ranges(ranges: &[(char, char)]) -> CharClass {
    let mut cc = CharClass::empty();
    for &(lo, hi) in ranges {
        cc.push_range(lo, hi);
    }
    cc
}

pub(super) fn builtin_class(b: Builtin) -> CharClass {
    CharClass::builtin(b)
}

pub(super) fn alt(branches: Vec<Node>) -> Node {
    reduce(Node::Alternate(branches), Dir::Forward)
}
