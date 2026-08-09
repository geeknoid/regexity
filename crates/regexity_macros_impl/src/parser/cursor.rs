//! The parser cursor: lookahead, consumption, and dialect gating.

use crate::builder::regex_options::RegexOptions;
use crate::dialect::{Dialect, DialectProfile};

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

    pub(super) fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    pub(super) fn peek_at(&self, off: usize) -> Option<char> {
        self.chars.get(self.pos + off).copied()
    }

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
