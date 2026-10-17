//! Groups, lookaround, conditionals, and inline option spans.

use crate::ast::{INFINITE, Node};
use crate::dialect::{Dialect, LookbehindWidth};
use crate::regex_options::RegexOptions;

use super::*;

impl Parser {
    pub(super) fn parse_group(&mut self) -> PResult<Node> {
        debug_assert_eq!(self.peek(), Some('('));
        self.pos += 1; // consume '('
        if self.peek() != Some('?') {
            // Under `(?n)` a bare `(…)` does not capture; only named groups do.
            // Restoring options at the close is what `scoped_options` is for, and
            // it makes this identical to `(?:…)` in every other respect.
            if self.options.contains(RegexOptions::EXPLICIT_CAPTURE) {
                return self.scoped_options(|p| {
                    let child = p.parse_alternation()?;
                    p.expect_close()?;
                    Ok(child)
                });
            }
            // Plain capturing group.
            self.next_capture += 1;
            let number = self.next_capture;
            let child = self.parse_capture_body(number)?;
            return Ok(Node::Capture {
                number,
                name: None,
                child: Box::new(child),
            });
        }
        // (? ... — inspect the construct.
        self.pos += 1; // consume '?'
        match self.peek() {
            // NOTE: `Some(':')` (a bare non-capturing `(?:...)`) is intentionally not
            // an explicit arm: it falls through to `parse_options_group`, whose `:`
            // branch parses the child with unchanged options — identical output, so an
            // explicit arm here would only add an equivalent (unkillable) delete mutant.
            Some('>') => {
                self.require(|p| p.atomic_groups, "the atomic group `(?>...)`")?;
                self.pos += 1;
                let child = self.scoped_options(|p| {
                    let child = p.parse_alternation()?;
                    p.expect_close()?;
                    Ok(child)
                })?;
                Ok(Node::Atomic(Box::new(child)))
            }
            Some('=') => {
                self.pos += 1;
                self.finish_lookaround(false, false)
            }
            Some('!') => {
                self.pos += 1;
                self.finish_lookaround(true, false)
            }
            Some('<') => self.parse_angle_group(),
            Some('\'') => self.parse_named_group_quote(),
            Some('P') => self.parse_python_group(),
            Some('(') => self.parse_conditional(),
            // `(?|...)` — a branch reset, where every alternative numbers its
            // capture groups from the same starting point.
            Some('|') => self.parse_branch_reset(),
            // `(?1)` — a subroutine call. Reached before `parse_options_group`
            // because a digit is not an inline flag, and the options reader
            // would otherwise stop on it and report a malformed flag group.
            Some(c) if c.is_ascii_digit() => self.parse_subroutine_call(),
            Some('#') => {
                if self.profile.dialect == Dialect::Rust {
                    return Err(self.err(
                        "the inline comment group `(?#...)` is not part of the Rust dialect",
                    ));
                }
                // (?# comment )
                while let Some(c) = self.bump() {
                    if c == ')' {
                        return Ok(Node::Empty);
                    }
                }
                Err(self.err("unterminated (?# comment"))
            }
            _ => self.parse_options_group(),
        }
    }

    /// `(?1)` — call capture group 1 as a subroutine. Already consumed `(?`.
    pub(super) fn parse_subroutine_call(&mut self) -> PResult<Node> {
        let start = self.pos;
        let index = self.parse_int()?;
        if !self.eat(')') {
            self.pos = start;
            return Err(
                self.err("malformed subroutine call: `(?N)` takes a group number and nothing else")
            );
        }
        // Diagnosed at the digits rather than past the `)`, so the caret lands
        // on the construct rather than on whatever follows it.
        let end = self.pos;
        self.pos = start;
        let node = self.subroutine_reference(index);
        self.pos = end;
        node
    }

    /// `(?|alt|alt|...)` — a branch reset group.
    ///
    /// Every alternative numbers its capturing groups from the same base, so
    /// `(?|(a)|(b))` has one group rather than two, and `(?|(a)|(b)(c))(d)` has
    /// three: the branches take 1 and 1-2, and `(d)` continues from the widest
    /// branch. Verified with `grep -P '(?|(a)|(b))'`, which reports `b` as
    /// group 1.
    ///
    /// The pre-scan makes the identical choice; if the two ever drift,
    /// `parse_with`'s reconciliation turns it into a build failure rather than a
    /// silently renumbered pattern.
    pub(super) fn parse_branch_reset(&mut self) -> PResult<Node> {
        self.require(|p| p.branch_reset, "the branch reset group `(?|...)`")?;
        self.pos += 1; // consume '|'
        let base = self.next_capture;
        let (branches, highest) = self.scoped_options(|p| {
            p.nested(|p| {
                let mut branches = Vec::new();
                let mut highest = base;
                loop {
                    p.next_capture = base;
                    branches.push(p.parse_concatenation()?);
                    highest = highest.max(p.next_capture);
                    if !p.eat('|') {
                        break;
                    }
                }
                p.expect_close()?;
                Ok((branches, highest))
            })
        })?;
        self.next_capture = highest;
        Ok(Node::alternate(branches))
    }

    pub(super) fn parse_angle_group(&mut self) -> PResult<Node> {
        // Already consumed `(?`. Now at `<`.
        self.pos += 1; // consume '<'
        match self.peek() {
            Some('=') => {
                self.pos += 1;
                self.finish_lookaround(false, true)
            }
            Some('!') => {
                self.pos += 1;
                self.finish_lookaround(true, true)
            }
            _ => {
                // (?<name>...) named capture
                let name = self.read_group_name('>')?;
                let number = self.number_for_name(&name);
                let child = self.parse_capture_body(number)?;
                Ok(Node::Capture {
                    number,
                    name: Some(name),
                    child: Box::new(child),
                })
            }
        }
    }

    /// The capture number a named group takes.
    ///
    /// Normally the next one. Under [`DialectProfile::shared_duplicate_names`]
    /// a name declared twice reuses the number the first declaration took, so
    /// `(?<a>x)(?<a>y)` is one group and both branches write the same slot --
    /// whichever participated last supplies the text, as in .NET. The pre-scan
    /// makes the identical choice; if the two ever drift, `parse_with`'s
    /// reconciliation turns it into a build failure rather than a silently
    /// renumbered pattern.
    pub(super) fn number_for_name(&mut self, name: &str) -> u32 {
        if self.profile.shared_duplicate_names
            && let Some(&number) = self.declared_names.get(name)
        {
            return number;
        }
        self.next_capture += 1;
        self.declared_names
            .insert(name.to_owned(), self.next_capture);
        self.next_capture
    }

    pub(super) fn parse_named_group_quote(&mut self) -> PResult<Node> {
        // (?'name'...)
        if self.profile.dialect == Dialect::Rust {
            return Err(self.err(
                "the named capture `(?'name'...)` is not part of the Rust dialect \
                 (use `(?<name>...)` or `(?P<name>...)`)",
            ));
        }
        self.bump(); // consume '\''
        let name = self.read_group_name('\'')?;
        let number = self.number_for_name(&name);
        let child = self.parse_capture_body(number)?;
        Ok(Node::Capture {
            number,
            name: Some(name),
            child: Box::new(child),
        })
    }

    /// Python-style constructs: `(?P<name>...)` named capture and `(?P=name)`
    /// named backreference. Already consumed `(?`; now at `P`.
    pub(super) fn parse_python_group(&mut self) -> PResult<Node> {
        self.pos += 1; // consume 'P'
        match self.peek() {
            Some('<') => {
                self.pos += 1; // consume '<'
                let name = self.read_group_name('>')?;
                let number = self.number_for_name(&name);
                let child = self.parse_capture_body(number)?;
                Ok(Node::Capture {
                    number,
                    name: Some(name),
                    child: Box::new(child),
                })
            }
            Some('=') => {
                self.require(|p| p.backreferences, "the backreference `(?P=name)`")?;
                self.pos += 1; // consume '='
                let name = self.read_group_name(')')?;
                let index = *self
                    .capture_names
                    .get(&name)
                    .ok_or_else(|| self.err("reference to undefined group name"))?;
                self.backreference(index)
            }
            _ => Err(self.err("expected (?P<name>...) or (?P=name)")),
        }
    }

    pub(super) fn read_group_name(&mut self, close: char) -> PResult<String> {
        let (s, end) = scan_until(&self.chars, self.pos, close);
        self.pos = end;
        if !self.eat(close) {
            return Err(self.err("unterminated group name"));
        }
        if s.is_empty() {
            return Err(self.err("empty group name"));
        }
        if self.profile.dialect == Dialect::Rust
            && s.chars().enumerate().any(|(index, c)| {
                if index == 0 {
                    c != '_' && !c.is_alphabetic()
                } else {
                    !matches!(c, '_' | '.' | '[' | ']') && !c.is_alphanumeric()
                }
            })
        {
            return Err(self.err("invalid capture group character"));
        }
        Ok(s)
    }

    /// Run `f` over a group's body and closing `)`, then restore the inline
    /// options that were in force at the `(`.
    ///
    /// A bare `(?i)` assigns `self.options` and returns nothing, so without a
    /// restore the change outlives the group it was written in and applies to the
    /// rest of the pattern. Every engine this crate models ends that scope at the
    /// enclosing group's close, and selecting a dialect is precisely the act of
    /// asking for that engine's semantics.
    ///
    /// The boundary is the group, not the alternation: `(a(?i)b|c)` matches `"C"`
    /// in PCRE and in the `regex` crate, because the change does carry into later
    /// branches of the same group. Restoring in `parse_alternation` would get that
    /// wrong, which is why this wraps the whole body including `expect_close` —
    /// under `x` the close itself is read with the group's own options.
    fn scoped_options<T>(&mut self, f: impl FnOnce(&mut Self) -> PResult<T>) -> PResult<T> {
        let saved = self.options;
        let out = f(self);
        self.options = saved;
        out
    }

    /// Parse the body of capture group `number` and its closing `)`, recording
    /// the group as open for the duration so that a backreference inside it can
    /// be recognised.
    pub(super) fn parse_capture_body(&mut self, number: u32) -> PResult<Node> {
        self.open_captures.push(number);
        let child = self.scoped_options(|p| {
            let child = p.parse_alternation()?;
            p.expect_close()?;
            Ok(child)
        });
        self.open_captures.pop();
        child
    }

    pub(super) fn finish_lookaround(&mut self, negative: bool, behind: bool) -> PResult<Node> {
        if behind {
            self.require(|p| p.lookbehind, "lookbehind `(?<=...)` / `(?<!...)`")?;
        } else {
            self.require(|p| p.lookahead, "lookahead `(?=...)` / `(?!...)`")?;
        }
        let child = self.in_assertion(behind, |p| {
            p.scoped_options(|p| {
                let child = p.parse_alternation()?;
                p.expect_close()?;
                Ok(child)
            })
        })?;
        if behind {
            self.check_lookbehind_width(&child)?;
        }
        Ok(Node::Lookaround {
            negative,
            behind,
            child: Box::new(child),
        })
    }

    /// Run `f` with the cursor marked as being inside an assertion, so that the
    /// constructs which cannot be compiled there can say so.
    ///
    /// `behind` additionally marks it as a *right-to-left* body, which is a
    /// stronger restriction than merely being an assertion.
    pub(super) fn in_assertion<T>(
        &mut self,
        behind: bool,
        f: impl FnOnce(&mut Self) -> PResult<T>,
    ) -> PResult<T> {
        self.assertion_depth += 1;
        self.behind_depth += u32::from(behind);
        let out = f(self);
        self.behind_depth -= u32::from(behind);
        self.assertion_depth -= 1;
        out
    }

    /// Enforce the dialect's limit on how much a lookbehind body's width may
    /// vary.
    ///
    /// `regexity` itself can match a lookbehind of any width, so this rejects
    /// patterns it could otherwise run. That is the point: the dialect is a
    /// promise about where the pattern is portable to, and silently accepting
    /// a lookbehind that the named engine would refuse to compile would make
    /// that promise worthless.
    pub(super) fn check_lookbehind_width(&self, child: &Node) -> PResult<()> {
        let (min, max) = child.width();
        let allowed = match self.profile.lookbehind_width {
            LookbehindWidth::Unbounded => return Ok(()),
            LookbehindWidth::Bounded => max != INFINITE,
            LookbehindWidth::Fixed => min == max,
        };
        if allowed {
            return Ok(());
        }
        let (requirement, wider): (&str, Vec<&str>) = match self.profile.lookbehind_width {
            LookbehindWidth::Fixed => (
                "must have a single fixed width",
                Self::dialects_allowing(LookbehindWidth::Bounded),
            ),
            LookbehindWidth::Bounded | LookbehindWidth::Unbounded => (
                "must have a bounded width",
                Self::dialects_allowing(LookbehindWidth::Unbounded),
            ),
        };
        Err(self.err(format!(
            "a lookbehind in the {} dialect {requirement} (this one can match {}); the {} dialects allow a wider lookbehind",
            self.profile.dialect.name(),
            describe_width(min, max),
            wider.join(", "),
        )))
    }

    /// Dialects whose lookbehind width limit is at least `least`.
    pub(super) fn dialects_allowing(least: LookbehindWidth) -> Vec<&'static str> {
        Dialect::all()
            .iter()
            .filter(|d| d.profile().lookbehind && d.profile().lookbehind_width >= least)
            .map(|d| Dialect::name(*d))
            .collect()
    }

    pub(super) fn parse_conditional(&mut self) -> PResult<Node> {
        self.require(|p| p.conditionals, "the conditional `(?(...)yes|no)`")?;
        // Forms: (?(name_or_number)yes|no) and (?(expr)yes|no).
        // First try a bare capture reference.
        let save = self.pos;
        self.pos += 1; // consume inner '('
        // Reference conditions end at the next ')'.
        if let Some(refid) = self.try_read_cond_reference() {
            let (yes, no) = self.parse_conditional_branches()?;
            return Ok(Node::BackreferenceConditional {
                index: refid,
                yes: Box::new(yes),
                no: Box::new(no),
            });
        }
        // Expression condition: rewind and parse the inner group.
        self.pos = save; // back to the inner '('
        // The condition is evaluated as a zero-width assertion, so it is one for
        // the purpose of the constructs that cannot live inside one.
        let cond = self.in_assertion(false, Self::parse_atom)?; // parses the `(...)` group
        let (yes, no) = self.parse_conditional_branches()?;
        Ok(Node::ExpressionConditional {
            cond: Box::new(cond),
            yes: Box::new(yes),
            no: Box::new(no),
        })
    }

    // Index-walk cursor: mutating the digit-loop `self.pos += 1` to `*=` never
    // advances, spinning forever (unkillable timeout mutant).
    #[cfg_attr(test, mutants::skip)]
    pub(super) fn try_read_cond_reference(&mut self) -> Option<u32> {
        let start = self.pos;
        // Numeric reference.
        if self.peek().is_some_and(|c| c.is_ascii_digit()) {
            let mut val = 0u32;
            while let Some(c) = self.peek() {
                if let Some(d) = c.to_digit(10) {
                    val = val.saturating_mul(10).saturating_add(d);
                    self.pos += 1;
                } else {
                    break;
                }
            }
            if self.peek() == Some(')') {
                self.pos += 1;
                return Some(val);
            }
            self.pos = start;
            return None;
        }
        // Named reference.
        let mut name = String::new();
        let mut p = self.pos;
        while let Some(&c) = self.chars.get(p) {
            if c == ')' {
                break;
            }
            if c == '(' || c == '|' {
                return None;
            }
            name.push(c);
            p += 1;
        }
        if self.chars.get(p) == Some(&')')
            && let Some(&num) = self.capture_names.get(&name)
        {
            self.pos = p + 1;
            return Some(num);
        }
        None
    }

    pub(super) fn parse_conditional_branches(&mut self) -> PResult<(Node, Node)> {
        self.scoped_options(|p| {
            let yes = p.parse_concatenation()?;
            let no = if p.eat('|') {
                p.parse_concatenation()?
            } else {
                Node::Empty
            };
            p.expect_close()?;
            Ok((yes, no))
        })
    }

    pub(super) fn parse_options_group(&mut self) -> PResult<Node> {
        // (?imsx-imsx) or (?imsx-imsx:...). Already consumed `(?`.
        let saved = self.options;
        let new_opts = self.read_inline_options(saved)?;
        match self.peek() {
            Some(':') => {
                self.pos += 1;
                self.scoped_options(|p| {
                    p.options = new_opts;
                    let child = p.parse_alternation()?;
                    p.expect_close()?;
                    Ok(child)
                })
            }
            Some(')') => {
                // Options change for the remainder of the current group.
                self.pos += 1;
                self.options = new_opts;
                Ok(Node::Empty)
            }
            _ => Err(self.err("invalid inline options group")),
        }
    }

    // Index-walk cursor: mutating the option-loop `self.pos += 1` steps to `*=`/`-=`
    // never advances, spinning forever (unkillable timeout mutants).
    #[cfg_attr(test, mutants::skip)]
    pub(super) fn read_inline_options(&mut self, base: RegexOptions) -> PResult<RegexOptions> {
        let mut opts = base;
        let mut negate = false;
        let rust = self.profile.dialect == Dialect::Rust;
        let mut seen = RegexOptions::NONE;
        let mut pending_negation = false;
        loop {
            match self.peek() {
                Some('-') => {
                    if rust && negate {
                        return Err(self.err("flag negation operator repeated"));
                    }
                    negate = true;
                    pending_negation = true;
                    self.pos += 1;
                }
                Some(c) if "imsxnURua".contains(c) => {
                    // Byte mode has no code points to test, so Unicode cannot be
                    // switched back on for part of the pattern the way
                    // `regex::bytes` allows with `(?u:...)`.
                    if c == 'u' && !negate && self.byte_mode() {
                        return Err(
                            self.err("`(?u)` is not available in byte mode: a byte haystack has no code points to match against")
                        );
                    }
                    // `n` exists only in .NET and PCRE. Accepting it elsewhere
                    // and ignoring it — which is what used to happen — lets a
                    // ported or mistyped pattern compile clean while every
                    // capture number shifts.
                    if c == 'n' && !self.profile.explicit_capture_flag {
                        return Err(self.err(format!(
                            "the `n` (explicit capture) inline flag is not part of the {} \
                             dialect; only the DotNet and Pcre dialects have `(?n)`",
                            self.profile.dialect.name(),
                        )));
                    }
                    // `a` narrows `\w`/`\d`/`\s`/`\b` to ASCII in Perl and
                    // Python. Java spells the opposite switch `(?U)` and the
                    // rest have no such letter, so accepting it there would
                    // silently narrow a pattern the named engine rejects.
                    if c == 'a' && !self.profile.ascii_flag {
                        return Err(self.err(format!(
                            "the `a` (ASCII) inline flag is not part of the {} dialect; \
                             only the Pcre and Python dialects have `(?a)`",
                            self.profile.dialect.name(),
                        )));
                    }
                    // `u` enables Unicode mode, which clears our `NON_UNICODE` flag,
                    // so its effect is inverted relative to the other letters.
                    let (flag, set) = match c {
                        'i' => (RegexOptions::IGNORE_CASE, !negate),
                        'm' => (RegexOptions::MULTILINE, !negate),
                        's' => (RegexOptions::SINGLELINE, !negate),
                        'x' => (RegexOptions::IGNORE_PATTERN_WHITESPACE, !negate),
                        'U' => (RegexOptions::SWAP_GREED, !negate),
                        'R' => (RegexOptions::CRLF, !negate),
                        'u' => (RegexOptions::NON_UNICODE, negate),
                        // `a` narrows only the shorthands, which is exactly what
                        // `ECMA_SCRIPT` means here; `\p{...}` keeps working.
                        'a' => (RegexOptions::ECMA_SCRIPT, !negate),
                        _ => (RegexOptions::EXPLICIT_CAPTURE, !negate),
                    };
                    if rust && seen.contains(flag) {
                        return Err(self.err("duplicate inline flag"));
                    }
                    seen |= flag;
                    pending_negation = false;
                    self.pos += 1;
                    if set {
                        opts |= flag;
                    } else {
                        opts = opts.without(flag);
                    }
                }
                _ => break,
            }
        }
        if rust {
            if pending_negation {
                return Err(self.err("dangling flag negation operator"));
            }
            if seen == RegexOptions::NONE && self.peek() == Some(')') {
                return Err(self.err("empty inline options group"));
            }
        }
        Ok(opts)
    }

    pub(super) fn expect_close(&mut self) -> PResult<()> {
        self.skip_ws();
        if self.eat(')') {
            Ok(())
        } else {
            Err(self.err("expected ')'"))
        }
    }
}
