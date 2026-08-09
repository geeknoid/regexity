use crate::external::BYTE_ORACLE;
use crate::{BSnap, BYTE_CASES, ORACLE_VERSIONS, POOL_PATTERNS, POOL_SEED};
use std::fmt::Write as _;
use std::sync::OnceLock;
/// One byte-mode case: the same shape as [`crate::Case`], over `&[u8]`.
///
/// A separate type rather than a generic parameter on [`crate::Case`], for the same
/// reason [`crate::BSnap`] is separate from [`crate::Snap`]: `Regex<str>` and `Regex<[u8]>`
/// have distinct methods with distinct return types, and any shared abstraction
/// would have to be written by the same reasoning the emitters use -- which is
/// the reasoning under test.
pub struct BCase {
    pub pattern: &'static str,
    pub case_insensitive: bool,
    pub multi_line: bool,
    pub dot_matches_new_line: bool,
    pub swap_greed: bool,
    pub eval: fn(&[u8]) -> BSnap,
    pub eval_unreduced: fn(&[u8]) -> BSnap,
    pub forced_backend: Option<&'static str>,
}

impl BCase {
    #[must_use]
    pub fn describe(&self, haystack: &[u8]) -> String {
        let mut s = String::new();
        let _ = write!(
            s,
            "pattern={:?} haystack={:?} bytes=true i={} m={} s={} U={} \
             ({BYTE_ORACLE}) \
             (REGEXITY_FUZZ_SEED={POOL_SEED} REGEXITY_FUZZ_PATTERNS={POOL_PATTERNS} oracles: {ORACLE_VERSIONS})",
            self.pattern,
            haystack,
            self.case_insensitive,
            self.multi_line,
            self.dot_matches_new_line,
            self.swap_greed,
        );
        if let Some(backend) = self.forced_backend {
            let _ = write!(s, " forced_backend={backend}");
        }
        s
    }

    pub(crate) fn oracle(&self) -> Option<regex::bytes::Regex> {
        regex::bytes::RegexBuilder::new(self.pattern)
            .unicode(false)
            .case_insensitive(self.case_insensitive)
            .multi_line(self.multi_line)
            .dot_matches_new_line(self.dot_matches_new_line)
            .swap_greed(self.swap_greed)
            .build()
            .ok()
    }
}

/// How many byte-mode cases have a usable `regex::bytes` oracle.
///
/// [`crate::check_bytes`] returns `Ok(Checked::Declined)` when the oracle declined a pattern, so a
/// pool the oracle rejected wholesale would pass vacuously and look exactly like
/// one that was checked. The sweeps assert on this.
#[must_use]
pub fn byte_oracles_available() -> usize {
    byte_oracles().iter().filter(|o| o.is_some()).count()
}

pub(super) fn byte_oracles() -> &'static [Option<regex::bytes::Regex>] {
    static ORACLES: OnceLock<Vec<Option<regex::bytes::Regex>>> = OnceLock::new();
    ORACLES.get_or_init(|| BYTE_CASES.iter().map(BCase::oracle).collect())
}
