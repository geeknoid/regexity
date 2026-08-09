//! The successful result of parsing a pattern.

use crate::fast_hash::FastHashMap;

use crate::ast::Node;

/// The successful result of parsing a pattern.
#[derive(Clone, Debug)]
pub(crate) struct ParsedRegex {
    /// The root of the node tree.
    pub(crate) root: Node,
    /// Total number of capturing groups (group 0 is the whole match, not counted here).
    pub(crate) capture_count: u32,
    /// Map from capture-group name to its 1-based number.
    pub(crate) capture_names: FastHashMap<String, u32>,
}
