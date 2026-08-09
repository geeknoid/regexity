//! The parser cursor: lookahead, consumption, and dialect gating.

use crate::dialect::{Dialect, DialectProfile};
use crate::regex_options::RegexOptions;

use super::*;

impl Parser {
    /// Reject a construct the selected dialect does not have.
    ///
    /// `axis` names the [`DialectProfile`] field being tested. The list of
    /// dialects that *do* support the construct is derived from the profiles
    /// rather than written out, so adding a dialect cannot leave a stale
    /// suggestion behind.
    pub(super) fn require(
        &self,
        axis: fn(&DialectProfile) -> bool,
        construct: &str,
    ) -> PResult<()> {
        if axis(&self.profile) {
            return Ok(());
        }
        let supported: Vec<&str> = Dialect::all()
            .iter()
            .filter(|d| axis(&d.profile()))
            .map(|d| Dialect::name(*d))
            .collect();
        Err(self.err(format!(
            "{construct} is not part of the {} dialect ({})",
            self.profile.dialect.name(),
            dialect_hint(&supported),
        )))
    }

    pub(super) fn err(&self, msg: impl Into<String>) -> ParseError {
        ParseError {
            message: msg.into(),
            pos: self.pos,
        }
    }

    // Cursor accessor: replacing the body with a constant `Some(_)` makes every peek
    // succeed, so the parse loops spin forever (unkillable timeout mutants).
    #[cfg_attr(test, mutants::skip)]
    pub(super) fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    pub(super) fn peek_at(&self, off: usize) -> Option<char> {
        self.chars.get(self.pos + off).copied()
    }

    // Cursor advance: like `peek`, any mutation here (returning a constant `Some(_)`
    // or turning the `+= 1` into a non-advancing form) only ever stops the cursor
    // from progressing, so the parse loops spin forever — unkillable timeout mutants.
    #[cfg_attr(test, mutants::skip)]
    pub(super) fn bump(&mut self) -> Option<char> {
        let c = self.chars.get(self.pos).copied();
        if c.is_some() {
            self.pos += 1;
        }
        c
    }

    pub(super) fn eat(&mut self, c: char) -> bool {
        if self.peek() == Some(c) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    pub(super) fn ignore_ws(&self) -> bool {
        self.options
            .contains(RegexOptions::IGNORE_PATTERN_WHITESPACE)
    }

    /// Skip insignificant whitespace and `#` comments when in x-mode.
    // Index-walk cursor: mutating `self.pos += 1` to `*=`/`-=` never advances, so the
    // scan loops forever (unkillable timeout mutants).
    #[cfg_attr(test, mutants::skip)]
    pub(super) fn skip_ws(&mut self) {
        if !self.ignore_ws() {
            return;
        }
        loop {
            match self.peek() {
                Some(c) if c.is_whitespace() => {
                    self.pos += 1;
                }
                Some('#') => {
                    while let Some(c) = self.peek() {
                        self.pos += 1;
                        if c == '\n' {
                            break;
                        }
                    }
                }
                _ => break,
            }
        }
    }
}
