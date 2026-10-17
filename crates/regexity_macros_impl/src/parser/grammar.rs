//! The structural grammar: alternation, concatenation, quantifiers, and atoms.

use crate::ast::{AnchorKind, INFINITE, LoopKind, Node, set_node};
use crate::char_class::CharClass;
use crate::regex_options::RegexOptions;

use super::*;

impl Parser {
    /// Run `f` one level deeper, refusing to descend past [`MAX_NESTING_DEPTH`].
    ///
    /// Both recursive cycles in the parser -- groups and bracketed classes --
    /// route through here, and they share one counter because what is being
    /// bounded is the native stack, which does not care which grammar rule
    /// consumed it.
    pub(super) fn nested<T>(&mut self, f: impl FnOnce(&mut Self) -> PResult<T>) -> PResult<T> {
        if self.depth >= MAX_NESTING_DEPTH {
            return Err(self.err(format!(
                "pattern nests more than {MAX_NESTING_DEPTH} levels deep; \
                 simplify it or split it into several patterns"
            )));
        }
        self.depth += 1;
        let result = f(self);
        self.depth -= 1;
        result
    }

    /// Parse an alternation, counting one level of nesting.
    ///
    /// This is the only structural cycle in the descent -- `parse_alternation`
    /// -> `parse_concatenation` -> `parse_quantified` -> `parse_atom` ->
    /// `parse_group` -> `parse_alternation` -- so bounding it here bounds the
    /// group side of the parser, and bounds the tree depth that `reduce` and
    /// `emit` will later recurse over.
    pub(super) fn parse_alternation(&mut self) -> PResult<Node> {
        self.nested(|p| {
            let mut branches = vec![p.parse_concatenation()?];
            while p.peek() == Some('|') {
                p.bump(); // consume '|'
                branches.push(p.parse_concatenation()?);
            }
            Ok(Node::alternate(branches))
        })
    }

    pub(super) fn parse_concatenation(&mut self) -> PResult<Node> {
        let mut nodes = Vec::new();
        loop {
            self.skip_ws();
            match self.peek() {
                None | Some('|' | ')') => break,
                _ => {}
            }
            // `\Q...\E` yields a *run* of literals rather than one atom, so it
            // is spliced in here instead of going through `parse_atom`. That is
            // also what makes a following quantifier bind to the last character
            // alone -- `\Qab\E+` is `a` then `b+`, as in PCRE and Java.
            if self.at_escape('Q') {
                self.require(|p| p.literal_quoting, "`\\Q...\\E` (literal quoting)")?;
                self.pos += 2;
                let quoted = self.take_quoted_span();
                if let Some((&last, init)) = quoted.split_last() {
                    for &c in init {
                        nodes.push(self.literal_atom(c, false));
                    }
                    let atom = self.literal_atom(last, false);
                    nodes.push(self.apply_quantifier(atom)?);
                }
                continue;
            }
            // A `\E` that closes nothing. PCRE and Java both ignore it, and
            // matching them is the point of selecting a dialect; a pattern
            // ported from either would otherwise fail to build over a construct
            // that means nothing there either.
            if self.at_escape('E') {
                self.require(|p| p.literal_quoting, "`\\Q...\\E` (literal quoting)")?;
                self.pos += 2;
                continue;
            }
            let atom = self.parse_quantified()?;
            nodes.push(atom);
        }
        Ok(Node::concat(nodes))
    }

    /// Whether the cursor sits on the two-character escape `\<c>`.
    pub(super) fn at_escape(&self, c: char) -> bool {
        self.chars.get(self.pos) == Some(&'\\') && self.chars.get(self.pos + 1) == Some(&c)
    }

    /// Consume the body of a `\Q...\E`, leaving the cursor past the `\E`.
    ///
    /// Every character is taken raw. Nothing here consults `x` mode, so
    /// whitespace and `#` inside the span stay literal, which is what quoting
    /// means; and nothing here consults the escape table, so `\Qa\.b\E` is the
    /// five characters `a`, `\`, `.`, `b` -- a backslash inside the span is
    /// itself literal.
    ///
    /// An unterminated span runs to the end of the pattern rather than erroring,
    /// which is again what PCRE and Java do.
    pub(super) fn take_quoted_span(&mut self) -> Vec<char> {
        let mut out = Vec::new();
        while let Some(&c) = self.chars.get(self.pos) {
            if self.at_escape('E') {
                self.pos += 2;
                return out;
            }
            out.push(c);
            self.pos += 1;
        }
        out
    }

    pub(super) fn parse_quantified(&mut self) -> PResult<Node> {
        let atom = self.parse_atom()?;
        let mut node = self.apply_quantifier(atom)?;
        // A dialect with nested quantifiers lets a second one bind to the loop
        // the first produced, so `a++` is `(?:a+)+` rather than a possessive
        // `a+`. Written as a loop because `a+++` is legal there too, and
        // recursion would be bounded only by the pattern's length.
        while self.profile.nested_quantifiers {
            self.skip_ws();
            if !self.at_quantifier() {
                break;
            }
            node = self.apply_quantifier(node)?;
        }
        Ok(node)
    }

    /// Whether the cursor sits on the start of a quantifier suffix.
    ///
    /// Only consulted for the *second* quantifier in a row, where it is what
    /// guarantees the loop above makes progress: `apply_quantifier` consumes at
    /// least the character this reports.
    pub(super) fn at_quantifier(&self) -> bool {
        match self.peek() {
            Some('*' | '+' | '?') => true,
            Some('{') => self.looks_like_quantifier(),
            _ => false,
        }
    }

    /// Apply the quantifier suffix, if any, that follows `atom`.
    pub(super) fn apply_quantifier(&mut self, atom: Node) -> PResult<Node> {
        self.skip_ws();
        let (min, max) = match self.peek() {
            Some('*') => {
                self.pos += 1;
                (0, INFINITE)
            }
            Some('+') => {
                self.pos += 1;
                (1, INFINITE)
            }
            Some('?') => {
                self.pos += 1;
                (0, 1)
            }
            Some('{') if self.looks_like_quantifier() => {
                self.pos += 1;
                self.parse_brace_quantifier()?
            }
            _ => return Ok(atom),
        };
        // Greediness suffix.
        let kind = if self.eat('?') {
            LoopKind::Lazy
        } else if self.peek() == Some('+') && !self.profile.nested_quantifiers {
            // `a*+` is possessive where the dialect has possessive quantifiers
            // and an error where it does not. A dialect that instead reads the
            // `+` as a *second* quantifier applied to `a*` is excluded here and
            // handled by `parse_quantified`, so the two readings can never
            // silently swap places.
            self.require(
                |p| p.possessive_quantifiers,
                "the possessive quantifier `+`",
            )?;
            self.pos += 1; // consume '+'
            LoopKind::Atomic
        } else {
            LoopKind::Greedy
        };
        // `(?U)` swaps the meaning of greedy and lazy (atomic is unaffected).
        let kind = if self.options.contains(RegexOptions::SWAP_GREED) {
            match kind {
                LoopKind::Greedy => LoopKind::Lazy,
                LoopKind::Lazy => LoopKind::Greedy,
                LoopKind::Atomic => LoopKind::Atomic,
            }
        } else {
            kind
        };
        // Rust's HIR drops the body only after its source has been validated.
        if max == 0 && self.profile.elides_zero_repetitions() {
            return Ok(Node::Empty);
        }
        Ok(make_loop(atom, min, max, kind))
    }

    // Index-walk cursor: mutating the digit-run `i += 1` steps to `*=` never advances,
    // spinning forever (unkillable timeout mutants).
    #[cfg_attr(test, mutants::skip)]
    pub(super) fn looks_like_quantifier(&self) -> bool {
        // Rust never falls back to a literal opening brace after an atom.
        if self.profile.dialect == crate::dialect::Dialect::Rust {
            return true;
        }
        // `{` starts a quantifier only if it parses as {n}, {n,}, or {n,m}.
        let mut i = self.pos + 1;
        let start = i;
        while self.chars.get(i).is_some_and(char::is_ascii_digit) {
            i += 1;
        }
        if i == start {
            return false; // need at least one digit
        }
        match self.chars.get(i) {
            Some('}') => true,
            Some(',') => {
                i += 1;
                while self.chars.get(i).is_some_and(char::is_ascii_digit) {
                    i += 1;
                }
                self.chars.get(i) == Some(&'}')
            }
            _ => false,
        }
    }

    pub(super) fn parse_brace_quantifier(&mut self) -> PResult<(u32, u32)> {
        let rust = self.profile.dialect == crate::dialect::Dialect::Rust;
        let parse_bound = |parser: &mut Self| -> PResult<u32> {
            if !rust {
                return parser.parse_int();
            }
            // Rust trims decimal edges even without x; only x joins digit runs.
            while parser.peek().is_some_and(char::is_whitespace) {
                parser.pos += 1;
            }
            parser.skip_ws();
            let mut value = None::<u32>;
            while let Some(c @ '0'..='9') = parser.peek() {
                let digit = u32::from(c) - u32::from('0');
                value = Some(
                    value
                        .unwrap_or(0)
                        .checked_mul(10)
                        .and_then(|n| n.checked_add(digit))
                        .ok_or_else(|| parser.err("number too large"))?,
                );
                parser.pos += 1;
                parser.skip_ws();
            }
            while parser.peek().is_some_and(char::is_whitespace) {
                parser.pos += 1;
            }
            value.ok_or_else(|| parser.err("expected a number"))
        };
        let min = parse_bound(self)?;
        let max = if self.eat(',') {
            if rust {
                self.skip_ws();
            }
            if self.peek() == Some('}') {
                INFINITE
            } else {
                parse_bound(self)?
            }
        } else {
            min
        };
        if !self.eat('}') {
            return Err(self.err("unterminated {n,m} quantifier"));
        }
        if max != INFINITE && max < min {
            return Err(self.err("quantifier {n,m} has n > m"));
        }
        if rust {
            self.skip_ws();
        }
        Ok((min, max))
    }

    // Index-walk cursor: mutating the digit-loop `self.pos += 1` to `*=` never
    // advances, spinning forever (unkillable timeout mutant).
    #[cfg_attr(test, mutants::skip)]
    pub(super) fn parse_int(&mut self) -> PResult<u32> {
        let start = self.pos;
        let mut val: u64 = 0;
        while let Some(c) = self.peek() {
            if let Some(d) = c.to_digit(10) {
                val = val * 10 + u64::from(d);
                if val > u64::from(u32::MAX) {
                    return Err(self.err("number too large"));
                }
                self.pos += 1;
            } else {
                break;
            }
        }
        if self.pos == start {
            return Err(self.err("expected a number"));
        }
        Ok(val as u32)
    }

    pub(super) fn parse_atom(&mut self) -> PResult<Node> {
        self.skip_ws();
        let c = match self.peek() {
            Some(c) => c,
            None => return Ok(Node::Empty),
        };
        match c {
            '(' => self.parse_group(),
            '[' => {
                let cc = self.parse_char_class()?;
                // JavaScript's `[]` and `[^]`, the only way an empty class can
                // be written. The empty set matches nothing and its complement
                // matches everything, line terminators included.
                if cc.items.is_empty() && !cc.has_ops() {
                    return Ok(if cc.negated {
                        set_node(CharClass::any(
                            true,
                            false,
                            self.line_terminator as char,
                            &[],
                        ))
                    } else {
                        Node::Nothing
                    });
                }
                Ok(set_node(cc))
            }
            '.' => {
                self.pos += 1;
                Ok(set_node(CharClass::any(
                    self.options.contains(RegexOptions::SINGLELINE),
                    self.options.contains(RegexOptions::CRLF),
                    self.line_terminator as char,
                    self.dialect_terminators().unwrap_or(&[]),
                )))
            }
            '^' => {
                self.pos += 1;
                Ok(Node::Anchor(
                    if self.options.contains(RegexOptions::MULTILINE) {
                        if self.options.contains(RegexOptions::CRLF) {
                            AnchorKind::BolCrlf
                        } else if let Some(set) = self.dialect_terminators() {
                            AnchorKind::BolAny {
                                set,
                                pair_crlf: self.profile.line_terminators.pairs_crlf(),
                                at_end: self.profile.caret_at_end_of_input,
                            }
                        } else {
                            AnchorKind::Bol
                        }
                    } else {
                        AnchorKind::Beginning
                    },
                ))
            }
            '$' => {
                self.pos += 1;
                Ok(Node::Anchor(
                    if self.options.contains(RegexOptions::MULTILINE) {
                        if self.options.contains(RegexOptions::CRLF) {
                            AnchorKind::EolCrlf
                        } else if let Some(set) = self.dialect_terminators() {
                            AnchorKind::EolAny {
                                set,
                                pair_crlf: self.profile.line_terminators.pairs_crlf(),
                            }
                        } else {
                            AnchorKind::Eol
                        }
                    } else if self.profile.dollar_before_final_terminator {
                        if let Some(set) = self.dialect_terminators() {
                            return Ok(Node::Anchor(AnchorKind::EndZAny(set)));
                        }
                        // .NET/Perl/Python/Java: `$` also matches just before a
                        // line terminator at the very end of the subject.
                        AnchorKind::EndZ
                    } else {
                        // `regex`/RE2 and JavaScript anchor at the true end.
                        AnchorKind::End
                    },
                ))
            }
            '\\' => self.parse_backslash(),
            '*' | '+' | '?' => Err(self.err("quantifier with nothing to repeat")),
            // Valid repetitions are consumed by apply_quantifier, never as atoms.
            '{' if self.profile.dialect == crate::dialect::Dialect::Rust => {
                Err(self.err("invalid repetition; escape a literal opening brace as `\\{`"))
            }
            _ => {
                self.bump(); // consume the literal char
                Ok(self.literal_atom(c, false))
            }
        }
    }

    /// A literal-character node, expanding a non-ASCII character to its UTF-8
    /// bytes in byte mode.
    ///
    /// In byte mode the matcher reads one byte at a time and views it as
    /// `U+0000..=U+00FF`, so a character above ASCII cannot be tested directly:
    /// it stands for the *sequence* of bytes that encode it. A raw-byte escape
    /// (`\xe9`) is already a single byte and is left alone.
    pub(super) fn literal_atom(&self, c: char, raw_byte: bool) -> Node {
        if !self.byte_mode() || raw_byte || c.is_ascii() {
            return self.literal_node(c);
        }
        let mut buf = [0u8; 4];
        // Case folding is ASCII-only in byte mode, so it cannot affect `c` here
        // and the encoded bytes need no further treatment.
        Node::Multi(c.encode_utf8(&mut buf).bytes().map(char::from).collect())
    }

    /// Whether the pattern is compiled to search `[u8]` haystacks.
    pub(super) fn byte_mode(&self) -> bool {
        self.options.contains(RegexOptions::BYTES)
    }

    pub(super) fn literal_node(&self, c: char) -> Node {
        if self.options.contains(RegexOptions::IGNORE_CASE) {
            let mut cc = CharClass::single(c);
            cc.fold_case(self.options.contains(RegexOptions::NON_UNICODE));
            if let Some(single) = cc.as_single_char() {
                Node::One(single)
            } else {
                Node::Set(cc)
            }
        } else {
            Node::One(c)
        }
    }
}
