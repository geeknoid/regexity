//! Backslash escapes: character shorthands, backreferences, Unicode properties,
//! and numeric escapes.

use crate::ast::{AnchorKind, BoundaryKind, Node, set_node};
use crate::char_class::{Builtin, CharClass};
use crate::dialect::{CapitalZAnchor, OpenGroupBackref, WordCharacters};
use crate::regex_options::RegexOptions;

use super::*;

/// `[\n\x0B\f\r\x85\u{2028}\u{2029}]` — the vertical-whitespace class PCRE/Perl
/// and Java spell `\v`. `\n`..`\r` is contiguous, so it collapses to one range.
const VERTICAL_WHITESPACE: &[(char, char)] =
    &[('\n', '\r'), ('\u{85}', '\u{85}'), ('\u{2028}', '\u{2029}')];

impl Parser {
    // ----- escapes ----------------------------------------------------------

    pub(super) fn parse_backslash(&mut self) -> PResult<Node> {
        self.pos += 1; // consume '\'
        let c = self.peek().ok_or_else(|| self.err("trailing backslash"))?;
        match c {
            'b' => {
                self.bump(); // consume 'b'
                Ok(Node::Boundary(
                    if self.profile.combining_marks_extend_words {
                        BoundaryKind::JavaBoundary
                    } else if self.ascii_word() {
                        BoundaryKind::EcmaBoundary
                    } else if self.python_word() {
                        BoundaryKind::PythonBoundary
                    } else if self.dotnet_word() {
                        BoundaryKind::DotNetBoundary
                    } else {
                        BoundaryKind::Boundary
                    },
                ))
            }
            'B' => {
                self.bump(); // consume 'B'
                Ok(Node::Boundary(
                    if self.profile.combining_marks_extend_words {
                        BoundaryKind::NonJavaBoundary
                    } else if self.ascii_word() {
                        BoundaryKind::NonEcmaBoundary
                    } else if self.python_word() {
                        BoundaryKind::NonPythonBoundary
                    } else if self.dotnet_word() {
                        BoundaryKind::NonDotNetBoundary
                    } else {
                        BoundaryKind::NonBoundary
                    },
                ))
            }
            'A' => {
                self.bump(); // consume 'A'
                self.require_text_anchors("\\A")?;
                Ok(Node::Anchor(AnchorKind::Beginning))
            }
            'G' => {
                self.bump(); // consume 'G'
                Ok(Node::Anchor(AnchorKind::Start))
            }
            'Z' => {
                self.bump(); // consume 'Z'
                match self.profile.capital_z {
                    CapitalZAnchor::BeforeFinalTerminator => Ok(Node::Anchor(
                        self.dialect_terminators()
                            .map_or(AnchorKind::EndZ, AnchorKind::EndZAny),
                    )),
                    // Python spells `\z` as `\Z`.
                    CapitalZAnchor::EndOfText => Ok(Node::Anchor(AnchorKind::End)),
                    CapitalZAnchor::Unsupported => Err(self.err(format!(
                        "`\\Z` is not part of the {} dialect \
                         (use `\\z` for the end of the text; \
                         the DotNet, Pcre and Java dialects have `\\Z`, \
                         where it also matches before a final line terminator)",
                        self.profile.dialect.name(),
                    ))),
                }
            }
            'z' => {
                self.bump(); // consume 'z'
                self.require_text_anchors("\\z")?;
                Ok(Node::Anchor(AnchorKind::End))
            }
            'k' => self.parse_named_backref(),
            '1'..='9' => {
                // With octal enabled, follow .NET: read the full decimal number; if
                // it names an existing capture group it is a backreference, otherwise
                // it is an octal escape (`\141` == 'a'). Without octal, always a
                // backreference.
                if self.options.contains(RegexOptions::OCTAL) {
                    let decimal = self.peek_decimal();
                    if decimal >= 1 && decimal <= self.capture_count_final {
                        self.parse_numbered_backref()
                    } else if let Some(d) = c.to_digit(8) {
                        self.pos += 1; // consume the leading octal digit
                        let ch = self.read_octal(d);
                        Ok(self.literal_node(ch))
                    } else {
                        // Leading 8/9 (not an octal digit) with no matching group is
                        // a literal digit, matching .NET (`\8` == "8"), rather than a
                        // reference to a nonexistent group.
                        self.pos += 1; // consume the digit
                        Ok(self.literal_node(c))
                    }
                } else {
                    self.parse_numbered_backref()
                }
            }
            _ => {
                // Shorthand class or literal escape.
                if let Some(b) = self.try_parse_class_shorthand()? {
                    let mut cc = CharClass::builtin(b);
                    // A bare `\p{..}` / POSIX shorthand needs the same case folding
                    // a bracketed one gets; `\d`/`\w`/`\s` fold to themselves.
                    if self.options.contains(RegexOptions::IGNORE_CASE) {
                        cc.fold_case(self.options.contains(RegexOptions::NON_UNICODE));
                    }
                    Ok(set_node(cc))
                } else {
                    let (ch, raw_byte) = self.parse_escaped_char()?;
                    Ok(self.literal_atom(ch, raw_byte))
                }
            }
        }
    }

    /// Reject `\A` / `\z` in a dialect that has no such anchor.
    ///
    /// A JavaScript `RegExp` reads both as a literal character, so accepting
    /// them as anchors would be exactly the silent divergence the dialect
    /// feature exists to prevent. Erroring is the honest answer.
    pub(super) fn require_text_anchors(&self, what: &str) -> PResult<()> {
        if self.profile.text_anchors {
            return Ok(());
        }
        Err(self.err(format!(
            "`{what}` is not part of the {} dialect, which reads it as a literal \
             character; use `^` or `$` instead",
            self.profile.dialect.name(),
        )))
    }

    /// Resolve a backreference, applying the dialect's rule for a reference to
    /// a group that is still open at this point in the pattern.
    ///
    /// `(a\1)` cannot ever see a completed group 1, and engines disagree about
    /// what to do: JavaScript matches empty, .NET/PCRE/Java fail the match, and
    /// Python refuses to compile the pattern.
    pub(super) fn backreference(&self, index: u32) -> PResult<Node> {
        let ignore_case = self.options.contains(RegexOptions::IGNORE_CASE);
        if !self.open_captures.contains(&index) {
            return Ok(Node::Backreference { index, ignore_case });
        }
        match self.profile.open_group_backref {
            OpenGroupBackref::MatchEmpty => Ok(Node::Backreference { index, ignore_case }),
            // The reference can never succeed, so the whole branch is dead.
            OpenGroupBackref::Fail => Ok(Node::Nothing),
            OpenGroupBackref::Reject => Err(self.err(format!(
                "cannot refer to capture group {index} from inside itself in the {} dialect \
                 (JavaScript matches the empty string here; .NET, Pcre and Java fail the match)",
                self.profile.dialect.name(),
            ))),
        }
    }

    pub(super) fn parse_named_backref(&mut self) -> PResult<Node> {
        self.require(|p| p.backreferences, "the backreference `\\k<name>`")?;
        self.pos += 1; // consume 'k'
        let open = self.bump();
        let close = match open {
            Some('<') => '>',
            Some('\'') => '\'',
            _ => return Err(self.err("malformed \\k backreference")),
        };
        let name = self.read_group_name(close)?;
        let index = *self
            .capture_names
            .get(&name)
            .ok_or_else(|| self.err("reference to undefined group name"))?;
        self.backreference(index)
    }

    pub(super) fn parse_numbered_backref(&mut self) -> PResult<Node> {
        self.require(|p| p.backreferences, "the backreference `\\1`")?;
        let mut val = 0u32;
        while let Some(c) = self.peek() {
            if let Some(d) = c.to_digit(10) {
                let next = val.saturating_mul(10).saturating_add(d);
                if next > self.next_capture_total() {
                    break;
                }
                val = next;
                self.pos += 1;
            } else {
                break;
            }
        }
        // `val == 0` means the very first digit already exceeded the number of
        // capture groups, so nothing was consumed. That is a reference to an
        // undefined group (e.g. `\2` with one group), not a backref to group 0.
        if val == 0 {
            return Err(self.err("reference to undefined group number"));
        }
        self.backreference(val)
    }

    pub(super) fn next_capture_total(&self) -> u32 {
        self.capture_count_final
    }

    /// Whether `\w`, `\d`, `\s`, `\b` and friends should use ASCII semantics.
    ///
    /// `ECMA_SCRIPT` narrows just these shorthands, the way a JavaScript
    /// `RegExp` without the `u` flag does; `NON_UNICODE` is the broader
    /// "Unicode off" switch and implies it.
    pub(super) fn ascii_word(&self) -> bool {
        self.options.contains(RegexOptions::ECMA_SCRIPT)
            || self.options.contains(RegexOptions::NON_UNICODE)
    }

    /// Whether `\w`, `\s` and `\b` follow Python's sets rather than UTS#18.
    ///
    /// Only consulted when [`ascii_word`](Self::ascii_word) is false, since an
    /// explicit "Unicode off" narrows both dialects to the same ASCII sets.
    pub(super) fn python_word(&self) -> bool {
        self.profile.word_characters == WordCharacters::Python
    }

    /// Whether `\w` and `\b` follow .NET's set rather than UTS#18. `\d` and
    /// `\s` agree with UTS#18 in .NET, so only the word shorthands differ.
    ///
    /// Only consulted when [`ascii_word`](Self::ascii_word) is false, for the
    /// same reason as [`python_word`](Self::python_word).
    pub(super) fn dotnet_word(&self) -> bool {
        self.profile.word_characters == WordCharacters::DotNet
    }

    /// `\d \w \s \D \W \S \p{..} \P{..}` — returns the built-in if `c` is one.
    pub(super) fn try_parse_class_shorthand(&mut self) -> PResult<Option<Builtin>> {
        let c = self.peek().unwrap();
        let ascii = self.ascii_word();
        let b = match c {
            'd' if ascii => Builtin::AsciiDigit,
            'D' if ascii => Builtin::AsciiNotDigit,
            'w' if ascii => Builtin::AsciiWord,
            'W' if ascii => Builtin::AsciiNotWord,
            's' if ascii => Builtin::AsciiSpace,
            'S' if ascii => Builtin::AsciiNotSpace,
            'w' if self.python_word() => Builtin::PythonWord,
            'W' if self.python_word() => Builtin::PythonNotWord,
            's' if self.python_word() => Builtin::PythonSpace,
            'S' if self.python_word() => Builtin::PythonNotSpace,
            'w' if self.dotnet_word() => Builtin::DotNetWord,
            'W' if self.dotnet_word() => Builtin::DotNetNotWord,
            'd' => Builtin::Digit,
            'D' => Builtin::NotDigit,
            'w' => Builtin::Word,
            'W' => Builtin::NotWord,
            's' => Builtin::Space,
            'S' => Builtin::NotSpace,
            // `\v` is the one escape whose *meaning* differs across dialects
            // rather than merely existing or not, so it is resolved from the
            // profile; where the dialect reads it as U+000B it falls through to
            // `parse_escaped_char`. `\V` exists only as this class, so in the
            // other dialects it reaches the unrecognized-escape rejection.
            'v' if self.profile.vertical_whitespace_class => {
                Builtin::CharRanges(VERTICAL_WHITESPACE.to_vec())
            }
            'V' if self.profile.vertical_whitespace_class => {
                Builtin::NotCharRanges(VERTICAL_WHITESPACE.to_vec())
            }
            'p' | 'P' => {
                // Keyed off the broad "Unicode off" switch rather than `ascii`:
                // a dialect that merely narrows `\w`/`\d`/`\s` to ASCII (as a
                // non-`u` JavaScript `RegExp` does) still understands a
                // `\p{...}` that was written out in full.
                if self.options.contains(RegexOptions::NON_UNICODE) {
                    return Err(self.err("\\p{...} is not available with Unicode disabled"));
                }
                self.bump(); // consume p/P
                let name = self.read_unicode_category()?;
                // Boolean Unicode properties, scripts, script extensions and
                // `Is<Block>` blocks resolve to baked code-point ranges at build
                // time (no runtime tables); general categories stay
                // runtime-resolved.
                let resolved = crate::unicode_blocks::block_ranges(&name)
                    .or_else(|| crate::unicode_props::property_to_ranges(&name));
                let builtin = match resolved {
                    Some(ranges) if c == 'p' => Builtin::CharRanges(ranges),
                    Some(ranges) => Builtin::NotCharRanges(ranges),
                    None => {
                        // A name whose category feature is switched off is a clear
                        // compile error rather than a silently empty match. The
                        // message names the one feature that would resolve it, not
                        // the umbrella, so acting on it does not drag in the other
                        // two categories' tables.
                        //
                        // Tested by `disabled_property_feature_errors`, which can
                        // only take this arm in a build with a category switched
                        // off; the `features` matrix in `ci.yml` is what supplies
                        // one. A coverage run over `--all-features` resolves every
                        // name and so reports this line unreached.
                        if let Some(feature) = crate::unicode_props::required_feature(&name) {
                            return Err(self.err(format!(
                                "\\p{{{name}}} requires the `{feature}` feature of regexity"
                            )));
                        }
                        // A `key=value` whose key we own (`age=`, `sc=`, `scx=`) but
                        // whose value did not resolve is a bad value, not a general
                        // category. Falling through would emit a runtime category
                        // lookup that can never match, so reject it outright.
                        if crate::unicode_props::is_known_property_key(&name) {
                            return Err(self.err(format!(
                                "\\p{{{name}}} is not a recognized Unicode property value"
                            )));
                        }
                        // What is left resolves neither from a build-time table
                        // nor from the runtime's own name lookup, so emitting it
                        // would produce a class that can never match. Reject it
                        // for the same reason as the branch above.
                        if !crate::unicode_props::is_runtime_category(&name) {
                            return Err(self.err(format!(
                                "\\p{{{name}}} is not a recognized Unicode property"
                            )));
                        }
                        if c == 'p' {
                            Builtin::UnicodeCategory(name)
                        } else {
                            Builtin::NotUnicodeCategory(name)
                        }
                    }
                };
                return Ok(Some(builtin));
            }
            _ => return Ok(None),
        };
        self.bump(); // consume the shorthand letter
        Ok(Some(b))
    }

    pub(super) fn read_unicode_category(&mut self) -> PResult<String> {
        // Short form: `\pL` / `\PN` — a single-letter category without braces.
        if self.peek() != Some('{') {
            let c = self
                .bump()
                .ok_or_else(|| self.err("expected category after \\p"))?;
            return Ok(c.to_string());
        }
        self.bump(); // consume '{'
        // The `}`-terminated name scan is isolated in the skipped `scan_until` helper
        // so its cursor walk can never spin (see `scan_until`).
        let (name, end) = scan_until(&self.chars, self.pos, '}');
        self.pos = end;
        if !self.eat('}') {
            return Err(self.err("unterminated \\p{...}"));
        }
        Ok(name)
    }

    /// Read up to two further octal digits after a leading octal value, yielding the
    /// encoded character (`first` is the already-consumed leading digit's value).
    pub(super) fn read_octal(&mut self, first: u32) -> char {
        let mut val = first;
        for _ in 0..2 {
            if let Some(d) = self.peek().and_then(|c| c.to_digit(8)) {
                val = val * 8 + d;
                self.pos += 1;
            } else {
                break;
            }
        }
        char::from_u32(val).unwrap_or('\u{FFFD}')
    }

    /// Peek the decimal value of the run of digits at the current position, without
    /// consuming. Used to disambiguate a numbered backreference from an octal escape.
    // Index-walk cursor: mutating the digit-loop `i += 1` to `*=` never advances,
    // spinning forever (unkillable timeout mutant).
    #[cfg_attr(test, mutants::skip)]
    pub(super) fn peek_decimal(&self) -> u32 {
        let mut val = 0u32;
        let mut i = self.pos;
        while let Some(d) = self.chars.get(i).and_then(|c| c.to_digit(10)) {
            val = val.saturating_mul(10).saturating_add(d);
            i += 1;
        }
        val
    }

    /// Parse an escaped literal character (not a class shorthand).
    ///
    /// Returns the character together with whether the escape named a **raw
    /// byte** rather than a code point. The two coincide outside byte mode, but
    /// in byte mode `\xe9` is the single byte `0xE9` while `\u00e9` is U+00E9,
    /// which is two bytes once encoded. `regex::bytes` draws the same line
    /// (`(?-u)\xe9` matches one byte, `(?-u)\x{e9}` matches two).
    pub(super) fn parse_escaped_char(&mut self) -> PResult<(char, bool)> {
        let c = self.bump().unwrap();
        // `\xNN` and the octal escapes name a byte value; everything else names a
        // character.
        let raw_byte = matches!(c, 'x' | '0'..='7');
        Ok((
            match c {
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                'f' => '\u{0C}',
                'v' => '\u{0B}',
                'a' => '\u{07}',
                'e' => '\u{1B}',
                '0'..='7' => {
                    // Octal: up to 3 octal digits total (first already consumed).
                    self.read_octal(c.to_digit(8).unwrap())
                }
                'x' => self.parse_hex(2)?,
                'u' => self.parse_hex(4)?,
                'c' => {
                    let ctrl = self
                        .bump()
                        .ok_or_else(|| self.err("malformed \\c escape"))?;
                    let up = ctrl.to_ascii_uppercase();
                    char::from_u32((up as u32) ^ 0x40).unwrap_or('\u{FFFD}')
                }
                // `\Q...\E` quotes a span literally. Reaching it here means it
                // was written somewhere the concatenation loop does not scan --
                // in practice, inside a character class. The catch-all below
                // would turn it into the sequence `Q`, `a`, *any char*, `b`,
                // `E`, the exact opposite of what it means, so it is named
                // separately and the diagnostic says which of the two reasons
                // applies.
                'Q' | 'E' => {
                    self.require(|p| p.literal_quoting, "`\\Q...\\E` (literal quoting)")?;
                    return Err(self.err(
                        "`\\Q...\\E` (literal quoting) is supported outside a character \
                         class but not inside one; escape the characters individually",
                    ));
                }
                // An alphabetic escape that reached here names nothing this
                // crate implements. Reading it as the bare letter is what PCRE,
                // Perl, Python and the `regex` crate all refuse to do, and it is
                // how `\h`, `\R`, `\N`, `\X` and `\K` would silently become the
                // letters `h`, `R`, `N`, `X` and `K`. A JavaScript `RegExp`
                // without `u` *does* read them as the letter, but the same is
                // true of `\A`, which `require_text_anchors` already rejects for
                // exactly this reason: a silent divergence is the one thing
                // selecting a dialect is meant to prevent.
                other if other.is_ascii_alphabetic() => {
                    return Err(self.err(format!(
                        "unrecognized escape `\\{other}`; \
                         write `\\\\{other}` for a literal backslash followed by \
                         `{other}`, or `{other}` for the letter",
                    )));
                }
                other => other, // escaped metacharacter / literal
            },
            raw_byte,
        ))
    }

    pub(super) fn parse_hex(&mut self, n: usize) -> PResult<char> {
        let mut val = 0u32;
        for _ in 0..n {
            let d = self
                .peek()
                .and_then(|c| c.to_digit(16))
                .ok_or_else(|| self.err("malformed hex escape"))?;
            val = val * 16 + d;
            self.bump(); // consume the hex digit
        }
        char::from_u32(val).ok_or_else(|| self.err("invalid code point in escape"))
    }
}
