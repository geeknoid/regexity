//! Character-class parsing, including nesting, set operations and POSIX classes.

use crate::char_class::{Builtin, CharClass, SetOp};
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
        let negated = self.eat('^');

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

        if first && self.peek() == Some(']') {
            cc.push_char(']');
            self.pos += 1;
        }

        loop {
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
                _ => self.parse_class_member(&mut cc)?,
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
            ClassAtom::Char(c) => c,
            ClassAtom::Builtin(b) => {
                cc.push_builtin(b);
                return Ok(());
            }
        };
        // Possible range lo-hi (but not if next is `-]` meaning literal dash, and
        // not if the `-` opens a `--` operator: `[a--b]` is `a` minus `b`).
        if self.peek() == Some('-')
            && !self.at_class_op()
            && self.peek_at(1) != Some(']')
            && self.peek_at(1).is_some()
        {
            self.pos += 1; // consume '-'
            match self.parse_class_atom(cc)? {
                ClassAtom::Char(hi) => {
                    if hi < lo {
                        return Err(self.err("character class range out of order"));
                    }
                    cc.push_range(lo, hi);
                }
                ClassAtom::Builtin(b) => {
                    // e.g. [a-\d] : treat dash as literal.
                    cc.push_char(lo);
                    cc.push_char('-');
                    cc.push_builtin(b);
                }
            }
        } else {
            cc.push_char(lo);
        }
        Ok(())
    }

    pub(super) fn parse_class_atom(&mut self, _cc: &mut CharClass) -> PResult<ClassAtom> {
        let c = self
            .peek()
            .ok_or_else(|| self.err("unterminated character class"))?;
        if c == '\\' {
            self.pos += 1;
            if let Some(b) = self.try_parse_class_shorthand()? {
                return Ok(ClassAtom::Builtin(b));
            }
            let (ch, raw_byte) = self.parse_escaped_char()?;
            self.check_class_char(ch, raw_byte)?;
            Ok(ClassAtom::Char(ch))
        } else {
            self.pos += 1;
            self.check_class_char(c, false)?;
            Ok(ClassAtom::Char(c))
        }
    }

    /// Reject a non-ASCII character inside a class in byte mode.
    ///
    /// A class tests one byte, so it cannot hold a character that takes several
    /// to encode; there is no correct single-byte reading of `[é]`. Erroring
    /// matches `regex::bytes`, which rejects `(?-u)[é]` with "Unicode not
    /// allowed here". Raw-byte escapes (`[\x80-\xff]`) are a byte range and
    /// stay allowed.
    pub(super) fn check_class_char(&self, c: char, raw_byte: bool) -> PResult<()> {
        if self.byte_mode() && !raw_byte && !c.is_ascii() {
            return Err(self.err(format!(
                "`{c}` is not available inside a character class in byte mode, because it \
                 takes more than one byte to encode; write the bytes out (e.g. \
                 `\\xc3\\xa9`) or drop the `bytes` option"
            )));
        }
        Ok(())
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
                Err(self.err("unknown POSIX class"))
            }
        } else {
            Ok(None)
        }
    }
}

pub(super) enum ClassAtom {
    Char(char),
    Builtin(Builtin),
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
