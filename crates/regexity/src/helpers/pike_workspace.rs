//! Shared heap workspace and tagged-walk frame types for native Pike matchers.
//!
//! Large native Pike span walks allocate their visited-epoch and frontier buffers
//! on the heap and reuse them across non-overlapping searches in `count`. Tagged
//! native Pike walks also share a fixed frame enum for closure traversal and
//! capture-slot rollback. Keeping these pattern-independent types here avoids
//! regenerating identical struct/enum definitions and constructors in every
//! emitted matcher module.

use alloc::vec;
use alloc::vec::Vec;

/// Reusable heap workspace for native Pike span walks with up to 2,048 states.
#[derive(Debug)]
pub struct NativeSpanWorkspace {
    /// Per-state visited epoch stamps.
    pub visited: Vec<u8>,
    /// Current epoch stamp.
    pub epoch: u8,
    /// Active frontier `(state, match_start)` pairs for the current byte.
    pub seeds: Vec<(u32, usize)>,
    /// Active frontier `(state, match_start)` pairs for the next byte.
    pub next_seeds: Vec<(u32, usize)>,
    /// Explicit epsilon-closure stack.
    pub stack: Vec<(u32, usize)>,
}

impl NativeSpanWorkspace {
    /// Allocates a zeroed visited buffer for `states` states and reserves the
    /// frontier and closure stacks.
    #[must_use]
    #[inline]
    pub fn new(states: usize, seeds_capacity: usize, stack_capacity: usize) -> Self {
        Self {
            visited: vec![0u8; states],
            epoch: 0,
            seeds: Vec::with_capacity(seeds_capacity),
            next_seeds: Vec::with_capacity(seeds_capacity),
            stack: Vec::with_capacity(stack_capacity),
        }
    }
}

/// Reusable heap workspace for native Pike span walks with more than 2,048 states.
#[derive(Debug)]
pub struct NativeSpanWorkspaceWide {
    /// Per-state visited epoch stamps.
    pub visited: Vec<u16>,
    /// Current epoch stamp.
    pub epoch: u16,
    /// Active frontier `(state, match_start)` pairs for the current byte.
    pub seeds: Vec<(u32, usize)>,
    /// Active frontier `(state, match_start)` pairs for the next byte.
    pub next_seeds: Vec<(u32, usize)>,
    /// Explicit epsilon-closure stack.
    pub stack: Vec<(u32, usize)>,
}

impl NativeSpanWorkspaceWide {
    /// Allocates a zeroed visited buffer for `states` states and reserves the
    /// frontier and closure stacks.
    #[must_use]
    #[inline]
    pub fn new(states: usize, seeds_capacity: usize, stack_capacity: usize) -> Self {
        Self {
            visited: vec![0u16; states],
            epoch: 0,
            seeds: Vec::with_capacity(seeds_capacity),
            next_seeds: Vec::with_capacity(seeds_capacity),
            stack: Vec::with_capacity(stack_capacity),
        }
    }
}

/// Explicit stack frame for native tagged Pike epsilon-closure traversal.
#[derive(Clone, Copy, Debug)]
pub enum DirectFrame {
    /// Enter `state` for the first time in this epoch.
    Visit(u32),
    /// Re-enter `state` after a nullable loop replay.
    Revisit(u32),
    /// Restore capture slot `0` to its previous offset `1` on backtrack.
    Restore(usize, Option<usize>),
}
