use crate::external::RTL_ORACLE;
use crate::{ORACLE_VERSIONS, POOL_PATTERNS, POOL_SEED, Snap};
use std::fmt::Write as _;
/// One right-to-left case: the same shape as [`crate::Case`], minus every oracle.
///
/// The missing oracle methods are the point. Neither `regex` nor `fancy-regex`
/// has a right-to-left mode, so there is nothing external to differ against, and
/// a type that simply cannot be handed to one makes that a compile-time fact
/// rather than a comment someone has to read. Reduce-parity is the whole check
/// available here -- and it is the check that would have caught `c43434b`, where
/// the two atomicity passes reasoned in pattern order rather than execution
/// order and `r"a\w*"` compiled right-to-left matched nothing at all.
pub struct RtlCase {
    pub pattern: &'static str,
    pub unicode: bool,
    pub case_insensitive: bool,
    pub multi_line: bool,
    pub dot_matches_new_line: bool,
    pub eval: fn(&str) -> Snap,
    /// The same pattern compiled right-to-left with the AST reduction pass
    /// disabled.
    pub eval_unreduced: fn(&str) -> Snap,
}

impl RtlCase {
    #[must_use]
    pub fn describe(&self, haystack: &str) -> String {
        let mut s = String::new();
        let _ = write!(
            s,
            "pattern={:?} haystack={:?} right_to_left=true dialect=DotNet i={} m={} s={} U={} \
             ({RTL_ORACLE}) \
             (REGEXITY_FUZZ_SEED={POOL_SEED} REGEXITY_FUZZ_PATTERNS={POOL_PATTERNS} oracles: {ORACLE_VERSIONS})",
            self.pattern,
            haystack,
            self.case_insensitive,
            self.multi_line,
            self.dot_matches_new_line,
            self.unicode,
        );
        s
    }
}
