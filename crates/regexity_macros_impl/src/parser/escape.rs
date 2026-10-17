//! Backslash escapes: character shorthands, backreferences, Unicode properties,
//! and numeric escapes.

use crate::ast::{AnchorKind, BoundaryKind, Node, set_node};
use crate::char_class::{Builtin, CharClass};
use crate::dialect::{CapitalZAnchor, Dialect, DialectProfile, OpenGroupBackref, WordCharacters};
use crate::regex_options::RegexOptions;

use super::*;

/// `[\n\x0B\f\r\x85\u{2028}\u{2029}]` — the vertical-whitespace class PCRE/Perl
/// and Java spell `\v`. `\n`..`\r` is contiguous, so it collapses to one range.
const VERTICAL_WHITESPACE: &[(char, char)] =
    &[('\n', '\r'), ('\u{85}', '\u{85}'), ('\u{2028}', '\u{2029}')];

/// `[\t \xA0\u1680\u180E\u2000-\u200A\u202F\u205F\u3000]` — the
/// horizontal-whitespace class PCRE/Perl and Java spell `\h`.
///
/// Measured one code point at a time against `grep -P` (PCRE2) and taken from
/// the `java.util.regex.Pattern` javadoc, which lists the identical set. Live
/// Perl 5.40 omits U+180E, which Unicode 6.3 moved out of the space separators;
/// PCRE2 and Java both kept it, and they are what the two dialects promise.
const HORIZONTAL_WHITESPACE: &[(char, char)] = &[
    ('\t', '\t'),
    (' ', ' '),
    ('\u{a0}', '\u{a0}'),
    ('\u{1680}', '\u{1680}'),
    ('\u{180e}', '\u{180e}'),
    ('\u{2000}', '\u{200a}'),
    ('\u{202f}', '\u{202f}'),
    ('\u{205f}', '\u{205f}'),
    ('\u{3000}', '\u{3000}'),
];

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
                    } else if self.ascii_word() && !self.profile.non_boundary_matches_empty {
                        BoundaryKind::NonPythonAsciiBoundary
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
                if self.profile.dialect == Dialect::Rust {
                    return Err(self.err("`\\G` is not part of the Rust dialect"));
                }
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
            // `\g` is PCRE/Perl's second backreference spelling, and in PCRE2
            // also the Oniguruma subroutine-call syntax. Both are gated: a
            // dialect without them reads `\g` as an unknown escape, which is
            // what every other engine here does.
            'g' if self.profile.g_backreferences => self.parse_g_escape(),
            // `\R` is any Unicode newline *sequence*, with `\r\n` taken as one
            // item that does not give the `\n` back. That is what the atomic
            // group is for: `perl -e '"\r\n" =~ /^\R\n$/'` does not match.
            'R' if self.profile.newline_sequence => {
                self.bump(); // consume 'R'
                Ok(Node::Atomic(Box::new(Node::Alternate(vec![
                    Node::Multi("\r\n".to_string()),
                    set_node(CharClass::builtin(Builtin::CharRanges(
                        VERTICAL_WHITESPACE.to_vec(),
                    ))),
                ]))))
            }
            'K' => {
                self.require(
                    |p| p.match_start_reset,
                    "`\\K` (reset the reported start of the match)",
                )?;
                self.bump(); // consume 'K'
                if self.assertion_depth > 0 {
                    return Err(self.err(
                        "`\\K` is not available inside a lookaround or a conditional's \
                         condition, whose body is matched on its own and then discarded, \
                         so a reported start set in there could outlive the branch that \
                         set it (PCRE2 has refused it in the same place since 10.38)",
                    ));
                }
                Ok(Node::MatchStartReset)
            }
            // `\<` and `\>` are the `regex` crate's directed word boundaries.
            // Everywhere else they are an escaped literal `<` or `>`, which is
            // what the fall-through below produces, so this has to stay gated.
            '<' if self.profile.directed_word_boundaries => {
                self.bump(); // consume '<'
                Ok(Node::Boundary(if self.ascii_word() {
                    BoundaryKind::AsciiWordStart
                } else {
                    BoundaryKind::WordStart
                }))
            }
            '>' if self.profile.directed_word_boundaries => {
                self.bump(); // consume '>'
                Ok(Node::Boundary(if self.ascii_word() {
                    BoundaryKind::AsciiWordEnd
                } else {
                    BoundaryKind::WordEnd
                }))
            }
            '0' if self.profile.dialect == Dialect::JavaScript
                && !self.javascript_legacy_numeric_escapes() =>
            {
                self.pos += 1; // consume '0'
                if self.peek().is_some_and(|next| next.is_ascii_digit()) {
                    return Err(
                        self.err("legacy octal escapes are not allowed in JavaScript Unicode mode")
                    );
                }
                Ok(self.literal_node('\0'))
            }
            '1'..='9' => {
                // JavaScript without `u` and explicit octal mode both read the
                // complete decimal run before deciding whether it names a capture.
                // Their fallback grammars differ only for a leading 4..=7:
                // JavaScript caps that form at two digits so the value fits a byte.
                if self.javascript_legacy_numeric_escapes() {
                    let decimal = self.peek_decimal();
                    if decimal >= 1 && decimal <= self.capture_count_final {
                        self.parse_numbered_backref()
                    } else if let Some(d) = c.to_digit(8) {
                        self.pos += 1; // consume the leading octal digit
                        let ch = self.read_javascript_legacy_octal(d);
                        Ok(self.literal_node(ch))
                    } else {
                        // Annex B's NonOctalDecimalEscape makes `\8` and `\9`
                        // identity escapes when they do not name captures.
                        self.pos += 1; // consume the digit
                        Ok(self.literal_node(c))
                    }
                } else if self.profile.dialect == Dialect::JavaScript {
                    // In Unicode mode DecimalEscape is one complete decimal
                    // integer. It cannot fall back to a shorter valid
                    // backreference followed by literal digits: with three
                    // groups, `\11` is an invalid reference to group 11, not
                    // `\1` followed by `1`.
                    let decimal = self.peek_decimal();
                    if decimal == 0 || decimal > self.capture_count_final {
                        Err(self.err("reference to undefined group number"))
                    } else {
                        self.parse_numbered_backref()
                    }
                } else if self.options.contains(RegexOptions::OCTAL) {
                    let decimal = self.peek_decimal();
                    if decimal >= 1 && decimal <= self.capture_count_final {
                        self.parse_numbered_backref()
                    } else if let Some(d) = c.to_digit(8) {
                        self.pos += 1; // consume the leading octal digit
                        let ch = self.read_octal(d);
                        Ok(self.literal_node(ch))
                    } else {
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
                    let (cp, raw_byte) = self.parse_escaped_char()?;
                    match char::from_u32(cp) {
                        Some(ch) => Ok(self.literal_atom(ch, raw_byte)),
                        // A lone UTF-16 surrogate, which only a dialect whose
                        // patterns are written against UTF-16 can name at all.
                        // No `str` holds one, so the atom can never match.
                        None => Ok(Node::Nothing),
                    }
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

    /// `\g...` — PCRE/Perl's second family of group references.
    ///
    /// Five spellings, and they split into two constructs rather than one:
    ///
    /// | spelling | meaning |
    /// |---|---|
    /// | `\g1`, `\g{1}` | backreference to group 1 |
    /// | `\g-1`, `\g{-1}` | backreference to the *n*-th most recently opened group |
    /// | `\g{name}` | backreference to a named group |
    /// | `\g<1>`, `\g<name>` | subroutine **call** |
    /// | `\g'1'`, `\g'name'` | subroutine **call** |
    ///
    /// The angle and quote forms are PCRE2's Oniguruma compatibility syntax and
    /// are a call, not a reference: `echo abcabc | grep -Po '(abc)\g<1>'` prints
    /// the whole six characters, while Perl 5.40 rejects the spelling outright.
    /// Reading them as backreferences would be a silent wrong answer, which is
    /// why they are separated here rather than folded together.
    fn parse_g_escape(&mut self) -> PResult<Node> {
        self.pos += 1; // consume 'g'
        let (close, call) = match self.peek() {
            Some('{') => ('}', false),
            Some('<') => ('>', true),
            Some('\'') => ('\'', true),
            // Bare `\g1` / `\g-1`, which run to the end of the digits.
            _ => {
                let negative = self.eat('-');
                if !self.peek().is_some_and(|c| c.is_ascii_digit()) {
                    return Err(self.err(
                        "malformed `\\g` escape: expected a group number, `{...}`, `<...>` or `'...'`",
                    ));
                }
                let index = self.parse_int()?;
                let index = self.relative_group(index, negative)?;
                self.require(|p| p.backreferences, "the backreference `\\g1`")?;
                return self.backreference(index);
            }
        };
        self.pos += 1; // consume the opening delimiter
        let negative = !call && self.eat('-');
        let body = self.read_group_name(close)?;
        let index = if let Ok(number) = body.parse::<u32>() {
            // A call checks its own range, and says so in the words `(?N)` uses;
            // routing it through the backreference check would report the same
            // mistake as a bad reference instead.
            if call {
                return self.subroutine_reference(number);
            }
            self.relative_group(number, negative)?
        } else if negative {
            return Err(self.err("malformed \\g escape: `-` must be followed by a number"));
        } else {
            *self
                .capture_names
                .get(&body)
                .ok_or_else(|| self.err("reference to undefined group name"))?
        };
        if call {
            return self.subroutine_reference(index);
        }
        self.require(|p| p.backreferences, "the backreference `\\g{1}`")?;
        self.backreference(index)
    }

    /// Resolve `\g{-n}`'s relative group number, or check an absolute one.
    ///
    /// A relative reference counts back from the most recently *opened* group,
    /// so `-1` in `(a)(b)\g{-1}` is group 2. Verified on Perl 5.40 and
    /// `grep -P`, both of which match `abb` there and `aba` for `\g{-2}`.
    fn relative_group(&self, number: u32, negative: bool) -> PResult<u32> {
        if !negative {
            if number == 0 || number > self.capture_count_final {
                return Err(self.err("reference to undefined group number"));
            }
            return Ok(number);
        }
        if number == 0 {
            return Err(self.err("relative group reference cannot be zero"));
        }
        self.next_capture
            .checked_add(1)
            .and_then(|opened| opened.checked_sub(number))
            .filter(|index| *index >= 1)
            .ok_or_else(|| self.err("relative group reference points before the first group"))
    }

    /// A call to capture group `index`, checked against the places it cannot be
    /// compiled.
    pub(super) fn subroutine_reference(&self, index: u32) -> PResult<Node> {
        self.require(|p| p.subroutine_calls, "the subroutine call `(?1)`")?;
        if index == 0 || index > self.capture_count_final {
            return Err(self.err(format!(
                "subroutine call to group {index}, which this pattern does not have"
            )));
        }
        if self.behind_depth > 0 {
            return Err(self.err(
                "a subroutine call is not available inside a lookbehind: the lookbehind's \
                 body is matched right to left, and the called group is compiled once and \
                 shared by every call site, so the two directions cannot both be served",
            ));
        }
        Ok(Node::SubroutineCall { index })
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
            // `\h` and `\H` exist only where the dialect says so; elsewhere they
            // reach the unrecognized-escape rejection, because a JavaScript
            // `RegExp` without `u` would silently read them as the letters.
            'h' if self.profile.horizontal_whitespace_class => {
                Builtin::CharRanges(HORIZONTAL_WHITESPACE.to_vec())
            }
            'H' if self.profile.horizontal_whitespace_class => {
                Builtin::NotCharRanges(HORIZONTAL_WHITESPACE.to_vec())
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
                let negated = c == 'P';
                // The dialect's own name space is consulted first, because two
                // of them collide with the shared UCD one: Java's `\p{Punct}`
                // is ASCII punctuation while the UCD alias of the same
                // spelling is the whole `P` category. See `super::properties`.
                if let Some(builtin) =
                    properties::dialect_property(self.profile.property_names, &name, negated)
                {
                    return Ok(Some(builtin));
                }
                // Boolean Unicode properties, scripts, script extensions and
                // `Is<Block>` blocks resolve to baked code-point ranges at build
                // time (no runtime tables); general categories stay
                // runtime-resolved.
                let resolved = crate::unicode_blocks::block_ranges(&name)
                    .or_else(|| crate::unicode_props::property_to_ranges(&name))
                    // `\p{IsLatin}`, `\p{IsWhite_Space}`: an `Is` prefix on a
                    // script or boolean property, which the `regex` crate and
                    // Perl both accept. Tried *after* the block table so that
                    // the documented `\p{IsGreek}` block keeps its meaning, and
                    // withheld from .NET, which spends the prefix on blocks.
                    .or_else(|| {
                        self.profile
                            .property_names
                            .is_prefix_names_property()
                            .then(|| name.strip_prefix("Is"))
                            .flatten()
                            .and_then(crate::unicode_props::property_to_ranges)
                    });
                let builtin = match resolved {
                    Some(ranges) if !negated => Builtin::CharRanges(ranges),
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
                        if negated {
                            Builtin::NotUnicodeCategory(name)
                        } else {
                            Builtin::UnicodeCategory(name)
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

    fn javascript_legacy_numeric_escapes(&self) -> bool {
        self.profile.dialect == Dialect::JavaScript
            && (self.options.contains(RegexOptions::ECMA_SCRIPT)
                || self.options.contains(RegexOptions::NON_UNICODE))
    }

    fn read_javascript_legacy_octal(&mut self, first: u32) -> char {
        let mut val = first;
        let trailing_digits = if first <= 3 { 2 } else { 1 };
        for _ in 0..trailing_digits {
            if let Some(d) = self.peek().and_then(|c| c.to_digit(8)) {
                val = val * 8 + d;
                self.pos += 1;
            } else {
                break;
            }
        }
        char::from_u32(val).expect("a JavaScript legacy octal escape fits in one byte")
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
    /// Returns the **code point** together with whether the escape named a
    /// **raw byte** rather than a code point. The two coincide outside byte
    /// mode, but in byte mode `\xe9` is the single byte `0xE9` while `\u00e9`
    /// is U+00E9, which is two bytes once encoded. `regex::bytes` draws the same
    /// line (`(?-u)\xe9` matches one byte, `(?-u)\x{e9}` matches two).
    ///
    /// The result is a `u32` rather than a `char` because a dialect whose
    /// patterns are written against UTF-16 may legitimately name a lone
    /// surrogate; see [`Self::code_point`].
    pub(super) fn parse_escaped_char(&mut self) -> PResult<(u32, bool)> {
        let c = self.bump().unwrap();
        // `\xNN` and the octal escapes name a byte value; everything else names a
        // character. The *braced* `\x{...}` is the exception: it names a code
        // point, which is why the flag is recomputed rather than taken from `c`.
        let mut raw_byte = matches!(c, 'x' | '0'..='7');
        Ok((
            match c {
                'n' => u32::from('\n'),
                'r' => u32::from('\r'),
                't' => u32::from('\t'),
                'f' => 0x0C,
                'v' => 0x0B,
                'a' => 0x07,
                'e' if self.profile.dialect != Dialect::Rust => 0x1B,
                '0'..='7' => {
                    if self.profile.dialect == Dialect::Rust
                        && !self.options.contains(RegexOptions::OCTAL)
                    {
                        return Err(self
                            .err("octal escapes require the `octal` option in the Rust dialect"));
                    }
                    // Octal: up to 3 octal digits total (first already consumed).
                    u32::from(self.read_octal(c.to_digit(8).unwrap()))
                }
                'x' | 'u' | 'U'
                    if self.profile.dialect == Dialect::Rust && (c == 'U' || self.ignore_ws()) =>
                {
                    // Rust permits x-mode whitespace/comments throughout both
                    // numeric forms, including between the prefix and `{`.
                    self.skip_ws();
                    let braced = self.eat('{');
                    let width = match c {
                        'x' => 2,
                        'u' => 4,
                        _ => 8,
                    };
                    let mut value = 0u32;
                    let mut digits = 0;
                    loop {
                        self.skip_ws();
                        if braced && self.eat('}') {
                            if digits == 0 {
                                return Err(
                                    self.err("hex escape needs at least one hexadecimal digit")
                                );
                            }
                            break;
                        }
                        if !braced && digits == width {
                            break;
                        }
                        let digit = self
                            .peek()
                            .and_then(|ch| ch.to_digit(16))
                            .ok_or_else(|| self.err("malformed hex escape"))?;
                        value = value.saturating_mul(16).saturating_add(digit);
                        digits += 1;
                        self.bump();
                    }
                    raw_byte = c == 'x' && !braced;
                    self.code_point(value)?
                }
                'x' if self.braced(|p| p.braced_hex_escape) => {
                    raw_byte = false;
                    self.parse_braced_hex("\\x{...}")?
                }
                'x' => self.parse_hex(2)?,
                'u' if self.braced(|p| p.braced_unicode_escape) => {
                    self.parse_braced_hex("\\u{...}")?
                }
                'u' => self.parse_hex(4)?,
                'c' if self.profile.dialect != Dialect::Rust => {
                    let ctrl = self
                        .bump()
                        .ok_or_else(|| self.err("malformed \\c escape"))?;
                    let up = ctrl.to_ascii_uppercase();
                    (up as u32) ^ 0x40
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
                other
                    if other.is_ascii_alphabetic()
                        || (self.profile.dialect == Dialect::Rust
                            && (!other.is_ascii()
                                || other.is_ascii_digit()
                                || matches!(other, '<' | '>'))) =>
                {
                    // A letter this crate *does* implement, but not in the
                    // selected dialect, gets the dialect diagnostic instead of
                    // the generic one: the construct exists, and the author
                    // needs to be told where rather than that it is unknown.
                    // Where the dialect does have it and this was still
                    // reached, the escape is being used somewhere it cannot go
                    // -- `[\R]`, a *sequence* inside a class -- and the generic
                    // message below is the right one.
                    if let Some((axis, construct)) = dialect_gated_escape(other) {
                        self.require(axis, construct)?;
                    }
                    return Err(self.err(format!(
                        "unrecognized escape `\\{other}`; \
                         write `\\\\{other}` for a literal backslash followed by \
                         `{other}`, or `{other}` for the letter",
                    )));
                }
                other => u32::from(other), // escaped metacharacter / literal
            },
            raw_byte,
        ))
    }

    /// Whether the cursor sits on a `{` that the dialect reads as the start of a
    /// braced numeric escape rather than as a literal brace.
    fn braced(&self, axis: fn(&DialectProfile) -> bool) -> bool {
        self.peek() == Some('{') && axis(&self.profile)
    }

    /// `{HHHH}` — the brace-delimited hexadecimal form of `\x` and `\u`.
    ///
    /// The `{` has been peeked but not consumed. At least one digit is
    /// required, as it is in every engine that has the form.
    fn parse_braced_hex(&mut self, what: &str) -> PResult<u32> {
        self.bump(); // consume '{'
        let mut val: u32 = 0;
        let mut digits = 0u32;
        while let Some(d) = self.peek().and_then(|c| c.to_digit(16)) {
            // Bail out on overflow rather than wrapping into a valid-looking
            // code point: `\x{FFFFFFFFF1}` must not silently become U+00F1.
            val = val.saturating_mul(16).saturating_add(d);
            digits += 1;
            self.bump(); // consume the hex digit
        }
        if digits == 0 {
            return Err(self.err(format!("`{what}` needs at least one hexadecimal digit")));
        }
        if !self.eat('}') {
            return Err(self.err(format!("unterminated `{what}` escape")));
        }
        self.code_point(val)
    }

    pub(super) fn parse_hex(&mut self, n: usize) -> PResult<u32> {
        let mut val = 0u32;
        for _ in 0..n {
            let d = self
                .peek()
                .and_then(|c| c.to_digit(16))
                .ok_or_else(|| self.err("malformed hex escape"))?;
            val = val * 16 + d;
            self.bump(); // consume the hex digit
        }
        self.code_point(val)
    }

    /// Validate a numeric escape's value.
    ///
    /// A scalar value passes. A lone UTF-16 surrogate passes *only* in a
    /// dialect whose escapes name code units — .NET, Java and JavaScript — where
    /// `[\uD800-\uDBFF]` is a real idiom for finding malformed text; `regexity`
    /// matches over `str`, so the caller turns such a value into a set no
    /// haystack can be in. Everywhere else it is the error the modelled engine
    /// gives (`grep -P '\x{D800}'`: "disallowed Unicode code point").
    pub(super) fn code_point(&self, val: u32) -> PResult<u32> {
        if char::from_u32(val).is_some() {
            return Ok(val);
        }
        if self.profile.utf16_escapes && (0xD800..=0xDFFF).contains(&val) {
            return Ok(val);
        }
        Err(self.err("invalid code point in escape"))
    }
}

/// One answer from a [`DialectProfile`], as the `require` gate takes it.
type DialectAxis = fn(&DialectProfile) -> bool;

/// The dialect axis a backslash-letter escape depends on, for the escapes this
/// crate implements in some dialects and not others.
///
/// Without this, a `\h` copied out of a PCRE pattern into a `Python` one is
/// reported as an escape nobody implements, which is both untrue and unhelpful.
/// `\v`/`\V` are deliberately absent: `\v` *is* implemented everywhere, as the
/// single character U+000B where the dialect does not read it as a class, so it
/// never reaches the rejection this feeds.
fn dialect_gated_escape(c: char) -> Option<(DialectAxis, &'static str)> {
    Some(match c {
        'h' | 'H' => (
            |p| p.horizontal_whitespace_class,
            "`\\h` / `\\H` (horizontal whitespace)",
        ),
        'R' => (|p| p.newline_sequence, "`\\R` (any newline sequence)"),
        'g' => (
            |p| p.g_backreferences,
            "the backreference `\\g1` / `\\g{name}`",
        ),
        'K' => (
            |p| p.match_start_reset,
            "`\\K` (reset the reported start of the match)",
        ),
        _ => return None,
    })
}
