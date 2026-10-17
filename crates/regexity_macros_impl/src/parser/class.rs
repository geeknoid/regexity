//! Character-class parsing, including nesting, set operations and POSIX classes.

use crate::char_class::{Builtin, CharClass, ClassItem, SetOp};
use crate::dialect::ClassSetOps;
use crate::regex_options::RegexOptions;

use super::*;

impl Parser {
    // ----- character classes ------------------------------------------------

    pub(super) fn parse_char_class(&mut self) -> PResult<CharClass> {
        let mut cc = self.parse_class_bracket()?;
        // Folded once, at the outermost bracket: `fold_case` already recurses
        // into set-operation operands.
        if self.options.contains(RegexOptions::IGNORE_CASE) {
            cc.fold_case(self.options.contains(RegexOptions::NON_UNICODE));
        }
        Ok(cc)
    }

    /// Parse one `[...]` bracket, including negation and any set operations,
    /// without case folding.
    ///
    /// The body is a sequence of operands separated by binary set operators.
    /// Every engine that has these operators gives them equal precedence and
    /// left associativity, so folding is a straight left-to-right accumulation
    /// into the first operand's `ops` list.
    pub(super) fn parse_class_bracket(&mut self) -> PResult<CharClass> {
        debug_assert_eq!(self.peek(), Some('['));
        self.pos += 1; // consume '['
        self.skip_class_ws();
        let negated = self.eat('^');
        self.skip_class_ws();

        // In JavaScript `[]` and `[^]` are the empty class and its complement,
        // so the `]` closes the bracket here rather than being the literal
        // first member it is everywhere else. Node: `/[]/.test("a")` is false
        // and `/[^]/.test("\n")` is true.
        if self.profile.empty_classes && self.peek() == Some(']') {
            self.pos += 1; // consume ']'
            let mut cc = CharClass::empty();
            cc.negated = negated;
            return Ok(cc);
        }

        // Classes nest too (`[[a-z]&&[^aeiou]]`), so this cycle needs the same
        // stack guard the group cycle has.
        let mut cc = self.nested(|p| p.parse_class_operand(true))?;
        while let Some(op) = self.eat_class_op() {
            let rhs = self.nested(|p| p.parse_class_operand(false))?;
            cc.ops.push((op, rhs));
        }

        if !self.eat(']') {
            // Unreachable, and kept as a backstop rather than deleted. The
            // operand loop stops only at `]` or at a set operator, and running
            // off the end inside it is reported by `parse_class_atom` with this
            // same message (see the note in `parse_class_operand`) -- so every
            // unterminated class is diagnosed before control returns here.
            // Dropping the check would turn a future loop that *can* stop
            // elsewhere into a silently accepted class rather than an error.
            return Err(self.err("unterminated character class"));
        }
        // regex-syntax joins adjacent scalar ranges across the surrogate gap
        // before complementing a plain class. Preserve that edge behavior, but
        // only after confirming there are no set operations: `[^a&&b]` applies
        // intersection before outer negation.
        if negated && self.profile.dialect == crate::dialect::Dialect::Rust && cc.ops.is_empty() {
            let left = cc
                .items
                .iter()
                .any(|item| matches!(item, ClassItem::Range(_, '\u{d7ff}')));
            let right = cc
                .items
                .iter()
                .any(|item| matches!(item, ClassItem::Range('\u{e000}', _)));
            if left && right {
                cc.items.retain_mut(|item| {
                    if let ClassItem::Range(lo, hi) = item {
                        if *hi == '\u{d7ff}' {
                            if *lo == *hi {
                                return false;
                            }
                            *hi = '\u{d7fe}';
                        }
                        if *lo == '\u{e000}' {
                            if *lo == *hi {
                                return false;
                            }
                            *lo = '\u{e001}';
                        }
                    }
                    true
                });
            }
        }
        // Negation is outermost: `[^a-z&&b]` is `!(a-z && b)`.
        cc.negated = negated;
        Ok(cc)
    }

    /// Parse one operand of a class body: the members up to the next set
    /// operator or the closing `]`.
    ///
    /// An empty operand is legal and means the empty set, matching the `regex`
    /// crate: `[&&a]` matches nothing and `[a~~]` matches `a`.
    ///
    /// `first` marks the operand that opens the bracket, which is the only place
    /// a leading `]` is a literal. On a later operand a `]` closes the class, so
    /// `[a~~]` is `a` minus nothing rather than an unterminated class.
    pub(super) fn parse_class_operand(&mut self, first: bool) -> PResult<CharClass> {
        let mut cc = CharClass::empty();

        self.skip_class_ws();
        if first && self.profile.dialect == crate::dialect::Dialect::Rust {
            // Opening dashes are literals, not ranges or subtraction operators.
            while self.eat('-') {
                cc.push_char('-');
                self.skip_class_ws();
            }
        }
        if first && cc.items.is_empty() && self.peek() == Some(']') {
            cc.push_char(']');
            self.pos += 1;
        }

        loop {
            self.skip_class_ws();
            match self.peek() {
                // NOTE: `None` (end-of-input mid-class) is intentionally not an explicit
                // arm: it falls through to `parse_class_member` -> `parse_class_atom`,
                // which returns the identical `Err("unterminated character class")`. An
                // explicit arm would only add an equivalent (unkillable) delete mutant.
                Some(']') => break,
                _ if self.at_class_op() => break,
                Some('-') if self.peek_at(1) == Some('[') && self.dotnet_subtraction() => {
                    // .NET set subtraction: `-[...]`, which must be the last element.
                    self.pos += 1;
                    let sub = self.parse_class_bracket()?;
                    cc.ops.push((SetOp::Difference, sub));
                    if self.peek() != Some(']') {
                        return Err(self.err("subtraction must be last in character class"));
                    }
                    break;
                }
                _ => {
                    self.parse_class_member(&mut cc)?;
                }
            }
        }
        Ok(cc)
    }

    /// Whether the dialect spells set subtraction .NET-style, as a trailing
    /// `-[...]` rather than a `--` operator.
    pub(super) fn dotnet_subtraction(&self) -> bool {
        self.profile.class_set_ops == ClassSetOps::DotNetSubtraction
    }

    /// Whether the cursor is on a binary set operator this dialect understands.
    ///
    /// Dialects without the operators treat `&`, `-`, and `~` as ordinary class
    /// members, so this must stay dialect-gated: guessing wrong silently changes
    /// what the class matches rather than producing an error.
    /// The dialect's own line-terminator set, or `None` when the single
    /// configured terminator applies.
    ///
    /// Returns `None` in CRLF mode as well: the `crlf` option is an explicit
    /// request for `\r\n` pairing, which no dialect set performs, so the
    /// explicit option wins over the dialect default.
    pub(super) fn dialect_terminators(&self) -> Option<&'static [char]> {
        if self.options.contains(RegexOptions::CRLF) {
            return None;
        }
        self.profile.line_terminators.chars()
    }

    pub(super) fn at_class_op(&self) -> bool {
        let two = |c: char| self.peek() == Some(c) && self.peek_at(1) == Some(c);
        match self.profile.class_set_ops {
            ClassSetOps::None | ClassSetOps::DotNetSubtraction => false,
            ClassSetOps::Intersection => two('&'),
            ClassSetOps::Full => two('&') || two('-') || two('~'),
        }
    }

    /// Consume a binary set operator if the cursor is on one.
    pub(super) fn eat_class_op(&mut self) -> Option<SetOp> {
        if !self.at_class_op() {
            return None;
        }
        let op = match self.peek() {
            Some('&') => SetOp::Intersection,
            Some('-') => SetOp::Difference,
            _ => SetOp::SymmetricDifference,
        };
        self.pos += 2; // consume the two operator characters
        Some(op)
    }

    fn skip_class_ws(&mut self) {
        if self.profile.dialect == crate::dialect::Dialect::Rust {
            self.skip_ws();
        }
    }

    fn class_range_lookahead(&self) -> Option<char> {
        if self.profile.dialect != crate::dialect::Dialect::Rust || !self.ignore_ws() {
            return self.peek_at(1);
        }
        let mut chars = self.chars[self.pos + 1..]
            .iter()
            .copied()
            .filter(|c| !c.is_whitespace());
        let next = chars.next();
        // Match regex-syntax's range lookahead: unlike cursor advancement, it
        // looks inside a comment after its opening hash rather than past it.
        if next == Some('#') {
            chars.next()
        } else {
            next
        }
    }

    pub(super) fn parse_class_member(&mut self, cc: &mut CharClass) -> PResult<()> {
        // POSIX class [[:alpha:]]
        if self.peek() == Some('[')
            && self.peek_at(1) == Some(':')
            && let Some(b) = self.try_parse_posix_class()?
        {
            cc.push_builtin(b);
            return Ok(());
        }
        // A nested class is a member of the enclosing one, unioned with the rest:
        // `[a[^b-z]]` is `a` or "not b-z". Only dialects with the operators have
        // nested classes; elsewhere `[` is a literal.
        if self.peek() == Some('[') && self.nested_classes_allowed() {
            let nested = self.parse_class_bracket()?;
            cc.union_with(nested);
            return Ok(());
        }
        let lo = self.parse_class_atom(cc)?;
        let lo = match lo {
            ClassAtom::CodePoint(cp) => cp,
            ClassAtom::Builtin(b) => {
                if self.profile.dialect == crate::dialect::Dialect::Rust {
                    self.skip_class_ws();
                    if self.peek() == Some('-')
                        && !matches!(self.class_range_lookahead(), Some(']' | '-'))
                        && self.peek_at(1).is_some()
                    {
                        return Err(self.err("character class range boundary must be a literal"));
                    }
                }
                cc.push_builtin(b);
                return Ok(());
            }
        };
        self.skip_class_ws();
        // Possible range lo-hi (but not if next is `-]` meaning literal dash, and
        // not if the `-` opens a `--` operator: `[a--b]` is `a` minus `b`, nor if
        // it opens .NET's `-[...]` subtraction, which `parse_class_operand`
        // handles and which would otherwise be read as a range ending at `[`).
        if self.peek() == Some('-')
            && !self.at_class_op()
            && !(self.dotnet_subtraction() && self.peek_at(1) == Some('['))
            && self.class_range_lookahead() != Some(']')
            && !(self.profile.dialect == crate::dialect::Dialect::Rust
                && self.class_range_lookahead() == Some('-'))
            && self.peek_at(1).is_some()
        {
            self.pos += 1; // consume '-'
            match self.parse_class_atom(cc)? {
                ClassAtom::CodePoint(hi) => {
                    if hi < lo {
                        return Err(self.err("character class range out of order"));
                    }
                    push_scalar_range(cc, lo, hi);
                }
                ClassAtom::Builtin(b) => {
                    if self.profile.dialect == crate::dialect::Dialect::Rust {
                        return Err(self.err("invalid range boundary, must be a literal"));
                    }
                    // Preserve the literal-dash reading in other dialects.
                    push_scalar_range(cc, lo, lo);
                    cc.push_char('-');
                    cc.push_builtin(b);
                }
            }
        } else {
            push_scalar_range(cc, lo, lo);
        }
        Ok(())
    }

    pub(super) fn parse_class_atom(&mut self, _cc: &mut CharClass) -> PResult<ClassAtom> {
        self.skip_class_ws();
        let c = self
            .peek()
            .ok_or_else(|| self.err("unterminated character class"))?;
        if c == '\\' {
            self.pos += 1;
            // `\b` is a word boundary everywhere *except* inside a class, where
            // the dialects that have it read it as the backspace U+0008. There
            // is no boundary to assert about a single class member, so the two
            // readings never compete; the dialect decides between the backspace
            // and an error, and the error has to name the dialects that do
            // implement it rather than call the escape unknown.
            if self.peek() == Some('b') {
                self.require(
                    |p| p.backspace_in_class,
                    "`\\b` as the backspace character inside a class",
                )?;
                self.pos += 1; // consume 'b'
                return Ok(ClassAtom::CodePoint(0x08));
            }
            if let Some(b) = self.try_parse_class_shorthand()? {
                return Ok(ClassAtom::Builtin(b));
            }
            let (cp, raw_byte) = self.parse_escaped_char()?;
            self.check_class_code_point(cp, raw_byte)?;
            Ok(ClassAtom::CodePoint(cp))
        } else {
            self.pos += 1;
            self.check_class_code_point(u32::from(c), false)?;
            Ok(ClassAtom::CodePoint(u32::from(c)))
        }
    }

    /// Reject a non-ASCII character inside a class in byte mode.
    ///
    /// A class tests one byte, so it cannot hold a character that takes several
    /// to encode; there is no correct single-byte reading of `[é]`. Erroring
    /// matches `regex::bytes`, which rejects `(?-u)[é]` with "Unicode not
    /// allowed here". Raw-byte escapes (`[\x80-\xff]`) are a byte range and
    /// stay allowed.
    pub(super) fn check_class_code_point(&self, cp: u32, raw_byte: bool) -> PResult<()> {
        if !self.byte_mode() || raw_byte || cp < 0x80 {
            return Ok(());
        }
        // A lone surrogate has no encoding at all, let alone a one-byte one.
        let what = char::from_u32(cp).map_or_else(|| format!("\\u{{{cp:X}}}"), |c| c.to_string());
        Err(self.err(format!(
            "`{what}` is not available inside a character class in byte mode, because it \
             takes more than one byte to encode; write the bytes out (e.g. \
             `\\xc3\\xa9`) or drop the `bytes` option"
        )))
    }

    /// Whether `[` inside a class opens a nested class rather than being a
    /// literal `[`. .NET has nested classes only in the `-[...]` subtraction
    /// position, which `parse_class_operand` handles itself.
    pub(super) fn nested_classes_allowed(&self) -> bool {
        matches!(
            self.profile.class_set_ops,
            ClassSetOps::Intersection | ClassSetOps::Full
        )
    }

    pub(super) fn try_parse_posix_class(&mut self) -> PResult<Option<Builtin>> {
        // At `[:`. Find closing `:]`.
        let start = self.pos;
        let mut p = self.pos + 2;
        let negated = self.chars.get(p) == Some(&'^');
        if negated {
            p += 1;
        }
        // The name scan walks an unbounded index; isolating it in a
        // progress-guaranteed helper keeps the cursor `+=` out of reach of
        // infinite-loop mutants (`*=`/`-=` would never advance).
        let (name, p) = scan_until(&self.chars, p, ':');
        if self.chars.get(p) == Some(&':') && self.chars.get(p + 1) == Some(&']') {
            if !self.profile.posix_classes {
                return Err(self.err(format!(
                    "the {} dialect has no POSIX bracket classes; it reads `[:{name}:]` as \
                     ordinary class members, so this would silently match something else",
                    self.profile.dialect.name(),
                )));
            }
            self.pos = p + 2;
            if let Some(b) = posix_to_builtin(&name, negated) {
                Ok(Some(b))
            } else {
                self.pos = start;
                if self.profile.dialect == crate::dialect::Dialect::Rust {
                    // Rust treats an unrecognized POSIX name as a nested class.
                    Ok(None)
                } else {
                    Err(self.err("unknown POSIX class"))
                }
            }
        } else {
            Ok(None)
        }
    }
}

pub(super) enum ClassAtom {
    /// A code point, which in a UTF-16 dialect may be a lone surrogate.
    CodePoint(u32),
    Builtin(Builtin),
}

/// Add `lo..=hi` to `cc`, keeping only the part that is scalar values.
///
/// The surrogate block holds none, so a range that reaches into it is clipped
/// and a range wholly inside it contributes nothing at all. That is the whole
/// scalar-domain reading of `[\uD800-\uDBFF]`: the malformed UTF-16 such a
/// class is written to find cannot occur in a `str`, so the class matches
/// nothing rather than failing to compile.
pub(super) fn push_scalar_range(cc: &mut CharClass, lo: u32, hi: u32) {
    const LAST_BEFORE_SURROGATES: u32 = 0xD7FF;
    const FIRST_AFTER_SURROGATES: u32 = 0xE000;
    let push = |cc: &mut CharClass, lo: u32, hi: u32| {
        if lo > hi {
            return;
        }
        let (Some(lo), Some(hi)) = (char::from_u32(lo), char::from_u32(hi)) else {
            return;
        };
        cc.push_range(lo, hi);
    };
    push(cc, lo, hi.min(LAST_BEFORE_SURROGATES));
    push(cc, lo.max(FIRST_AFTER_SURROGATES), hi);
}

/// Resolve a POSIX bracket class (e.g. `alpha`) to its built-in, in positive or
/// `negated` (`[:^alpha:]`) form. POSIX classes are ASCII-only (matching the
/// `regex` crate, the POSIX standard, and the AT&T test suite), independent of
/// Unicode mode.
pub(super) fn posix_to_builtin(name: &str, negated: bool) -> Option<Builtin> {
    let ranges = |r: Vec<(char, char)>| {
        if negated {
            Builtin::NotCharRanges(r)
        } else {
            Builtin::CharRanges(r)
        }
    };
    Some(match name {
        "alnum" => ranges(vec![('0', '9'), ('A', 'Z'), ('a', 'z')]),
        "alpha" => ranges(vec![('A', 'Z'), ('a', 'z')]),
        "ascii" => ranges(vec![('\0', '\u{7f}')]),
        "blank" => ranges(vec![('\t', '\t'), (' ', ' ')]),
        "cntrl" => ranges(vec![('\0', '\u{1f}'), ('\u{7f}', '\u{7f}')]),
        "digit" => {
            if negated {
                Builtin::AsciiNotDigit
            } else {
                Builtin::AsciiDigit
            }
        }
        "graph" => ranges(vec![('!', '~')]),
        "lower" => ranges(vec![('a', 'z')]),
        "print" => ranges(vec![(' ', '~')]),
        "punct" => ranges(vec![('!', '/'), (':', '@'), ('[', '`'), ('{', '~')]),
        "space" => {
            if negated {
                Builtin::AsciiNotSpace
            } else {
                Builtin::AsciiSpace
            }
        }
        "upper" => ranges(vec![('A', 'Z')]),
        "word" => {
            if negated {
                Builtin::AsciiNotWord
            } else {
                Builtin::AsciiWord
            }
        }
        "xdigit" => ranges(vec![('0', '9'), ('A', 'F'), ('a', 'f')]),
        _ => return None,
    })
}
