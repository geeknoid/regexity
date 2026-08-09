//! Places where an oracle is known to be wrong, and the comparison is skipped.
//!
//! The differential drivers treat any disagreement as a defect in `regexity`,
//! which is the right default and is wrong in a handful of named corners. Each
//! oracle here is a stand-in rather than the specification — `fancy-regex` is a
//! Rust backtracker standing in for PCRE, and the `regex` crate is a finite
//! automaton standing in for itself — and where a stand-in has been *shown* to
//! disagree with the thing it stands in for, comparing against it reports a
//! failure that a reader has to re-derive from first principles before
//! discarding.
//!
//! # Every exclusion here is evidence, not suspicion
//!
//! An exclusion is a hole in the test suite, so the bar for adding one is that
//! the oracle has been demonstrated wrong against an independent authority —
//! not that a case failed and looked hard. Each variant of [`Exclusion`] names
//! the authority that settled it. An exclusion that cannot cite one does not
//! belong here; the case belongs in `docs/TODO.md` as an open question instead.
//!
//! # Why the rules are narrow
//!
//! The failure mode of an exclusion is that it grows quietly until it swallows
//! the corpus, and a sweep that comes back green having compared nothing looks
//! exactly like a sweep that came back green. So each rule is written to match
//! the demonstrated shape and not the neighbourhood around it — skipping every
//! pattern containing `\p` under `i`, or every pattern containing `(?-`, would
//! be far easier to write and would hide real defects in a large and
//! interesting corner. For the same reason every skip is *counted* and printed,
//! and [`sweep_oracle`](../../tests/fuzz.rs) asserts a floor on the fraction
//! actually compared.
//!
//! # Why this parses the pattern itself
//!
//! The shapes are structural — "inside a capturing group", "the operand of an
//! unbounded repeat can match empty" — so recognising them needs a parse rather
//! than a `contains` test, for the reasons `gen.rs`'s `scan_quantifiers`
//! documents at length: the same byte means different things inside a character
//! class, after an escape, or after another quantifier.
//!
//! It deliberately does *not* reach for `regexity`'s own parser, which is
//! private to the compiler crate in any case. An exclusion decided by the
//! engine under test is circular: a bug in that engine's notion of "can match
//! empty" would switch off the very comparison that would have caught it. A
//! second, independent reading of the pattern text is the point.

use std::ops::Not as _;

use crate::Case;

/// A comparison that is skipped because the oracle is known to be wrong.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Exclusion {
    /// `fancy-regex` matches `(?i)\P{Lu}` against `"a"`; PCRE and `regexity` do
    /// not.
    ///
    /// Caseless matching folds `a` to `A`, which *is* an uppercase letter, so
    /// `\P{Lu}` has nothing to match. PCRE is the authority and agrees with
    /// `regexity`: `printf 'a\n' | grep -Pi '^\P{Lu}$'` finds nothing, and
    /// dropping the `i` makes it find the line.
    ///
    /// The rule is not "a Unicode property under `i`" but "a property that case
    /// folding can move a character into or out of", which is the cased
    /// properties and no others. `\p{Greek}` under `i` is compared as usual,
    /// because folding cannot make a character Greek.
    CasedPropertyUnderCaseless,

    /// `fancy-regex` carries an inline flag setting past the close of the
    /// capturing group that encloses it.
    ///
    /// A flag setting applies from where it appears to the end of the enclosing
    /// group, so in `(?i)((?-i)x)|c` the `-i` stops at that group's close and
    /// the `c` is still caseless, which matches `"A"`. `fancy-regex` answers
    /// `None`. Perl is the authority and agrees with `regexity`. The
    /// neighbouring shape settles that this is about the capturing form rather
    /// than about inline flags: with a non-capturing inner group,
    /// `(?i)(?:(?-i)x)|c`, `fancy-regex` gets it right.
    ///
    /// The rule is a flag *setting* — `(?i)`, `(?-i)`, `(?im-sx)` — lexically
    /// inside a capturing group. A *scoped* span `(?i:…)` carries its own
    /// close and is compared as usual, as is the overwhelmingly common setting
    /// at the head of a pattern.
    InlineFlagInCapture,

    /// `fancy-regex` compares a backreference under `i` without full Unicode
    /// case folding, so a character whose fold is not a plain uppercase /
    /// lowercase pair fails to match itself.
    ///
    /// On `"\u{1e9e}\u{00df}"` — capital sharp s followed by small sharp s —
    /// `(?i)(.)\1` finds nothing under `fancy-regex`, while `regexity` matches
    /// both characters. Three independent authorities agree with `regexity`:
    /// PCRE (`grep -Poi '(.)\1'`), Perl and Python all match the pair.
    ///
    /// The boundary was mapped rather than guessed. `fancy-regex` folds ASCII
    /// (`(?i)(a)\1` matches `"aA"`) and folds the ordinary bicameral pairs
    /// Δ/δ, É/é and even Σ/ς, but fails on ẞ/ß, İ/i, K (U+212A)/k and S/ſ. So
    /// the defect is neither "non-ASCII" nor "multi-character folds"; it is a
    /// scatter of individual characters, and encoding *which* ones would mean
    /// re-implementing the oracle's bug inside the harness.
    ///
    /// The rule is therefore drawn one step wider than the demonstrated shape,
    /// but along the two axes that matter: the pattern must contain a
    /// backreference, the case must be caseless, and the haystack must contain
    /// a non-ASCII character. Caseless backreferences over ASCII — the common
    /// and interesting shape — are still compared, as is every non-ASCII
    /// haystack against a pattern with no backreference in it.
    CaselessBackreferenceFold,

    /// The `regex` crate compiles an unbounded repeat of an empty-able body
    /// differently from a bounded one, and the two disagree.
    ///
    /// On `"bbaa"`, `(?:[ab]??){1,10}a` gives `(0, 3)` — agreeing with
    /// `regexity`, Perl and Python — while `(?:[ab]??){1,}a` and
    /// `(?:[ab]??)+a` give `(0, 4)`. Four characters cannot reach a bound of
    /// ten, so the two forms differ only in how they compile and not in what
    /// they mean. Here the oracle is its own authority and contradicts itself,
    /// which is why this is an exclusion rather than a conformance item: there
    /// is no single behaviour to conform to.
    ///
    /// A battery of ten other empty-able-loop shapes — `(?:a?)+b`, `(?:a*)+b`,
    /// `(?:|a)+b`, `(?:a??)*b` and so on — found `regexity`, Perl, Python and
    /// the `regex` crate in agreement on every one, so the divergence is this
    /// shape and not empty-loop conventions at large.
    UnboundedNullableRepeat,
}

impl Exclusion {
    /// One line naming the oracle's defect, for the sweep's tally.
    pub fn reason(self) -> &'static str {
        match self {
            Self::CasedPropertyUnderCaseless => {
                "fancy-regex matches a cased Unicode property under `i` where PCRE does not"
            }
            Self::InlineFlagInCapture => {
                "fancy-regex leaks an inline flag setting out of a capturing group"
            }
            Self::CaselessBackreferenceFold => {
                "fancy-regex compares a backreference under `i` without full Unicode case folding"
            }
            Self::UnboundedNullableRepeat => {
                "the regex crate compiles an unbounded repeat of an empty-able body \
                 inconsistently with a bounded one"
            }
        }
    }
}

/// Why the `fancy-regex` comparison should be skipped for `case`, if it should.
///
/// `haystack` is the string the comparison would run on, because one of the
/// three rules is not decidable from the pattern alone: `fancy-regex` folds a
/// backreference correctly over most of Unicode and wrongly over a handful of
/// characters, so restricting the skip to non-ASCII haystacks keeps the common
/// caseless-backreference shape under test.
pub fn fancy(case: &Case, haystack: &str) -> Option<Exclusion> {
    if case.case_insensitive && has_cased_property(case.pattern) {
        return Some(Exclusion::CasedPropertyUnderCaseless);
    }
    if has_flag_setting_in_capture(case.pattern) {
        return Some(Exclusion::InlineFlagInCapture);
    }
    if case.case_insensitive && !haystack.is_ascii() && has_backreference(case.pattern) {
        return Some(Exclusion::CaselessBackreferenceFold);
    }
    None
}

/// Why the `regex` crate comparison should be skipped for `pattern`, if it
/// should.
///
/// Takes the pattern rather than a case, because the `str` and `[u8]` pools
/// carry different case types and the rule reads neither's flags. The byte pool
/// reaches the same shape as the `str` one and must not be left comparing
/// against a divergence the `str` pool already skips.
pub fn regex(pattern: &str) -> Option<Exclusion> {
    has_unbounded_nullable_repeat(pattern).then_some(Exclusion::UnboundedNullableRepeat)
}

/// Unicode property values that simple case folding can move a character into
/// or out of.
///
/// Deliberately a list of the cased properties rather than a test, because the
/// answer has to be conservative in the direction of *comparing*: a property
/// wrongly called cased silently stops being tested, while one wrongly called
/// stable produces a visible failure that gets it added here.
///
/// Both the short and long forms appear, since either may be written.
const CASED_PROPERTIES: &[&str] = &[
    "Lu",
    "Ll",
    "Lt",
    "Uppercase_Letter",
    "Lowercase_Letter",
    "Titlecase_Letter",
    "Uppercase",
    "Lowercase",
    "Cased",
    "Changes_When_Uppercased",
    "Changes_When_Lowercased",
    "Changes_When_Titlecased",
    "Changes_When_Casefolded",
    "Changes_When_Casemapped",
];

/// Whether `pattern` contains a backreference: `\1`…`\9`, `\k<name>`,
/// `\k'name'` or `\k{name}`.
///
/// A digit escape inside a character class is an octal escape and never a
/// backreference, so classes are skipped wholesale — as is the byte after any
/// other escape, which must not be read as the start of anything.
fn has_backreference(pattern: &str) -> bool {
    let bytes = pattern.as_bytes();
    let mut i = 0;
    let mut in_class = false;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' if i + 1 < bytes.len() => {
                let next = bytes[i + 1];
                if !in_class && (next.is_ascii_digit() && next != b'0' || next == b'k') {
                    return true;
                }
                i += 2;
                continue;
            }
            b'[' if !in_class => in_class = true,
            b']' if in_class => in_class = false,
            _ => {}
        }
        i += 1;
    }
    false
}

/// Whether `pattern` names a cased Unicode property, in either `\p{…}` or the
/// one-letter `\pL` form.
fn has_cased_property(pattern: &str) -> bool {
    let bytes = pattern.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'\\' || i + 1 >= bytes.len() {
            i += 1;
            continue;
        }
        // A `\p`/`\P` is a property; any other escape is a literal pair and the
        // second byte must not be read as the start of anything.
        if bytes[i + 1] != b'p' && bytes[i + 1] != b'P' {
            i += 2;
            continue;
        }
        let rest = &pattern[i + 2..];
        let name = if let Some(inner) = rest.strip_prefix('{') {
            match inner.find('}') {
                Some(end) => &inner[..end],
                None => return false,
            }
        } else {
            // `\pL` names a one-letter property, which is never cased: the
            // cased values are all two letters or a long name.
            i += 2;
            continue;
        };
        // `\p{sc=Greek}` and `\p{Script=Greek}` name a script, never a cased
        // property; the value after `=` is what is being asserted.
        let value = name.rsplit('=').next().unwrap_or(name);
        if CASED_PROPERTIES
            .iter()
            .any(|p| p.eq_ignore_ascii_case(value.trim()))
        {
            return true;
        }
        i += 2 + name.len();
    }
    false
}

/// Whether `pattern` contains an inline flag *setting* inside a capturing group
/// whose leak out of that group could change an answer.
///
/// The second half is what keeps the rule narrow. `fancy-regex` carries the
/// setting past the group's close, so the two engines can only differ if
/// something follows that close for the flag to be wrongly applied to. In
/// `a((?-i)b)` nothing does and the case is compared as usual; in
/// `(?i)((?-i)x)|c` the `|c` does, and that is the shape Perl settled.
///
/// Without the second half this excluded 594 of 4266 cells on one pool -- an
/// eighth of the `fancy-regex` comparison -- because the generator emits
/// `((?-i)…)` readily. With it, only the cells that could actually diverge are
/// skipped.
fn has_flag_setting_in_capture(pattern: &str) -> bool {
    let bytes = pattern.as_bytes();
    let mut i = 0;
    let mut in_class = false;
    // One entry per open group: whether it is capturing, and whether a flag
    // setting has been seen inside it.
    let mut open: Vec<(bool, bool)> = Vec::new();

    while i < bytes.len() {
        match bytes[i] {
            b'\\' => {
                i += 2;
                continue;
            }
            b'[' if !in_class => in_class = true,
            b']' if in_class => in_class = false,
            b'(' if !in_class => {
                let kind = group_kind(&pattern[i..]);
                if kind == GroupKind::FlagSetting {
                    // The setting's scope is the group that encloses it, so it
                    // is the innermost enclosing *capturing* group whose close
                    // the leak crosses.
                    if let Some(entry) = open.iter_mut().rev().find(|(cap, _)| *cap) {
                        entry.1 = true;
                    }
                    // Step past the setting's own `)`, which closes nothing and
                    // would otherwise be read as closing the group around it.
                    i += pattern[i..].find(')').map_or(1, |off| off + 1);
                    continue;
                }
                open.push((kind == GroupKind::Capturing, false));
            }
            b')' if !in_class => {
                if let Some((_, leaks)) = open.pop()
                    && leaks
                    && follows_something(&pattern[i + 1..])
                {
                    return true;
                }
            }
            _ => {}
        }
        i += 1;
    }
    false
}

/// Whether anything the leaked flag could apply to follows a group's close.
///
/// Quantifiers on the group itself and the closes of enclosing groups are not
/// something to apply a flag *to*, so they are stepped over; a `|` is, because
/// what follows it is in the leaked scope.
fn follows_something(tail: &str) -> bool {
    tail.trim_start_matches([')', '*', '+', '?'])
        .trim_start_matches(|c: char| c.is_ascii_digit() || c == '{' || c == '}' || c == ',')
        .trim_start_matches([')', '*', '+', '?'])
        .is_empty()
        .not()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum GroupKind {
    /// `(…)`.
    Capturing,
    /// `(?i)`, `(?-i)`, `(?im-sx)` — a setting that runs to the enclosing
    /// group's close and opens no group of its own.
    FlagSetting,
    /// `(?:…)`, `(?i:…)`, `(?=…)`, `(?>…)`, a named capture — anything else.
    Other,
}

/// Classify the group opening at the start of `s`, which begins with `(`.
fn group_kind(s: &str) -> GroupKind {
    let rest = &s[1..];
    let Some(after) = rest.strip_prefix('?') else {
        return GroupKind::Capturing;
    };
    // A flag setting is `?` then only flag letters and `-`, then `)`. Anything
    // else -- `:`, `=`, `!`, `<`, `>`, `P`, `'` -- opens a group.
    let mut seen = false;
    for c in after.chars() {
        match c {
            ')' => {
                return if seen {
                    GroupKind::FlagSetting
                } else {
                    GroupKind::Other
                };
            }
            'i' | 'm' | 's' | 'x' | 'u' | 'U' | 'R' | 'a' | 'L' | 'p' | '-' => seen = true,
            _ => return GroupKind::Other,
        }
    }
    GroupKind::Other
}

/// How many bytes introduce the group at the start of `s`, before its body.
///
/// `(` for a capturing group, `(?:` and the other three-byte forms, `(?<=` and
/// `(?<!`, a named capture's whole `(?<name>`, and a scoped flag span's
/// `(?flags:`. An unrecognised `(?…` is treated as two bytes, which puts the
/// reader inside the group rather than past it -- the conservative direction,
/// since it can only make the scan read more text as a body.
fn intro_len(s: &str) -> usize {
    let Some(after) = s.strip_prefix("(?") else {
        return 1;
    };
    match after.as_bytes().first() {
        Some(b':' | b'>' | b'=' | b'!' | b'#') => 3,
        Some(b'<') => match after.as_bytes().get(1) {
            Some(b'=' | b'!') => 4,
            // `(?<name>` -- a named capture.
            _ => after.find('>').map_or(2, |off| off + 3),
        },
        Some(b'P') => after.find('>').map_or(2, |off| off + 3),
        Some(b'\'') => after[1..].find('\'').map_or(2, |off| off + 4),
        // `(?flags:` -- a scoped span. `group_kind` has already ruled out the
        // setting form, so a `:` must follow.
        _ => after.find(':').map_or(2, |off| off + 3),
    }
}

/// Whether `pattern` applies an unbounded repeat to an operand that can match
/// the empty string.
fn has_unbounded_nullable_repeat(pattern: &str) -> bool {
    Parser::new(pattern).scan()
}

/// A minimal structural reader over pattern text.
///
/// It answers two questions and no others: can this sub-expression match the
/// empty string, and is any unbounded repeat applied to one that can. Anything
/// it does not recognise is treated as a non-empty literal, which is the
/// conservative direction — it makes the scan *miss* an exclusion, producing a
/// visible failure, rather than invent one and silently stop comparing.
struct Parser<'a> {
    bytes: &'a [u8],
    src: &'a str,
    pos: usize,
    /// Set when an unbounded repeat over a nullable operand is seen.
    found: bool,
}

impl<'a> Parser<'a> {
    fn new(src: &'a str) -> Self {
        Self {
            bytes: src.as_bytes(),
            src,
            pos: 0,
            found: false,
        }
    }

    fn scan(mut self) -> bool {
        self.alternation();
        self.found
    }

    /// `concat ('|' concat)*`, returning whether the whole can match empty.
    fn alternation(&mut self) -> bool {
        let mut nullable = self.concat();
        while self.peek() == Some(b'|') {
            self.pos += 1;
            nullable |= self.concat();
        }
        nullable
    }

    /// A run of quantified atoms, stopping at `|` or an unmatched `)`.
    fn concat(&mut self) -> bool {
        let mut nullable = true;
        while let Some(c) = self.peek() {
            if c == b'|' || c == b')' {
                break;
            }
            nullable &= self.quantified();
        }
        nullable
    }

    /// One atom and any quantifier on it.
    fn quantified(&mut self) -> bool {
        let atom_nullable = self.atom();
        let mut nullable = atom_nullable;
        // A quantifier may itself be followed by a possessive `+` or a lazy `?`,
        // which are modes rather than further quantifiers.
        while let Some((min_zero, unbounded)) = self.quantifier() {
            if unbounded && atom_nullable {
                self.found = true;
            }
            nullable |= min_zero;
        }
        nullable
    }

    /// Read a quantifier if one is present, as `(min is zero, no upper bound)`.
    fn quantifier(&mut self) -> Option<(bool, bool)> {
        let q = match self.peek()? {
            b'*' => (true, true),
            b'+' => (false, true),
            b'?' => (true, false),
            b'{' => return self.counted(),
            _ => return None,
        };
        self.pos += 1;
        self.mode();
        Some(q)
    }

    /// `{n}`, `{n,}` or `{n,m}`; anything else is a literal brace.
    fn counted(&mut self) -> Option<(bool, bool)> {
        let close = self.src[self.pos..].find('}')? + self.pos;
        let body = &self.src[self.pos + 1..close];
        let numeric = !body.is_empty()
            && body.bytes().all(|b| b.is_ascii_digit() || b == b',')
            && body.starts_with(|c: char| c.is_ascii_digit());
        if !numeric {
            return None;
        }
        let min_zero = body.starts_with('0');
        let unbounded = body.ends_with(',');
        self.pos = close + 1;
        self.mode();
        Some((min_zero, unbounded))
    }

    /// Consume a trailing `?` (lazy) or `+` (possessive) after a quantifier.
    fn mode(&mut self) {
        if matches!(self.peek(), Some(b'?' | b'+')) {
            self.pos += 1;
        }
    }

    /// One atom, returning whether it can match the empty string.
    fn atom(&mut self) -> bool {
        match self.peek() {
            None => true,
            Some(b'(') => self.group(),
            Some(b'[') => {
                self.class();
                false
            }
            Some(b'\\') => self.escape(),
            Some(b'^' | b'$') => {
                self.pos += 1;
                true
            }
            Some(_) => {
                // One character of literal text, which may be multi-byte.
                let c = self.src[self.pos..].chars().next().unwrap_or('\0');
                self.pos += c.len_utf8();
                false
            }
        }
    }

    fn group(&mut self) -> bool {
        let head = &self.src[self.pos..];
        if group_kind(head) == GroupKind::FlagSetting {
            // `(?i)` matches empty and carries its own close.
            self.pos += head.find(')').map_or(head.len(), |off| off + 1);
            return true;
        }
        let intro = intro_len(head);
        // A lookaround consumes nothing, so it is nullable whatever its body is.
        let zero_width = matches!(
            &head[..intro.min(head.len())],
            "(?=" | "(?!" | "(?<=" | "(?<!"
        );
        self.pos += intro;
        let inner = self.alternation();
        if self.peek() == Some(b')') {
            self.pos += 1;
        }
        zero_width || inner
    }

    fn class(&mut self) {
        // `[` then an optional `^`, then an optional literal `]`, then members.
        self.pos += 1;
        if self.peek() == Some(b'^') {
            self.pos += 1;
        }
        if self.peek() == Some(b']') {
            self.pos += 1;
        }
        while let Some(c) = self.peek() {
            match c {
                b'\\' => self.pos += 2,
                b']' => {
                    self.pos += 1;
                    return;
                }
                _ => self.pos += 1,
            }
        }
    }

    /// An escape, returning whether it can match the empty string.
    fn escape(&mut self) -> bool {
        let next = self.bytes.get(self.pos + 1).copied();
        self.pos += 2;
        match next {
            // Zero-width assertions.
            Some(b'b' | b'B' | b'A' | b'z' | b'Z' | b'G' | b'K') => true,
            // A backreference can match empty, because the group it names can.
            Some(b'0'..=b'9') => true,
            // `\p{…}` carries a braced name past the two bytes already taken.
            Some(b'p' | b'P') => {
                if self.peek() == Some(b'{') {
                    self.pos += self.src[self.pos..].find('}').map_or(0, |off| off + 1);
                } else if self.pos < self.bytes.len() {
                    self.pos += 1;
                }
                false
            }
            _ => false,
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cased_property_is_recognised_in_both_forms() {
        assert!(has_cased_property(r"\p{Lu}"));
        assert!(has_cased_property(r"x\P{Ll}y"));
        assert!(has_cased_property(r"\p{Lowercase}"));
        assert!(has_cased_property(r"\p{gc=Lu}"));
    }

    /// The rule has to be about *cased* properties, not about properties: an
    /// exclusion that swallowed `\p{Greek}` would stop testing a large corner.
    #[test]
    fn a_fold_stable_property_is_not_excluded() {
        assert!(!has_cased_property(r"\p{Greek}"));
        assert!(!has_cased_property(r"\p{Nd}"));
        assert!(!has_cased_property(r"\pL"));
        assert!(!has_cased_property(r"\p{sc=Greek}"));
    }

    /// `\\p` is a literal backslash followed by a `p`, not a property.
    #[test]
    fn an_escaped_backslash_does_not_start_a_property() {
        assert!(!has_cased_property(r"\\p{Lu"));
    }

    #[test]
    fn a_flag_setting_inside_a_capture_is_recognised() {
        assert!(has_flag_setting_in_capture(r"(?i)((?-i)x)|c"));
        assert!(has_flag_setting_in_capture(r"((?-i)x)y"));
        assert!(has_flag_setting_in_capture(r"(x((?-i)y)z)"));
    }

    /// The leak is only observable if the flag has something after the group to
    /// be wrongly applied to. Excluding these too costs an eighth of the
    /// `fancy-regex` comparison for no gain.
    #[test]
    fn a_flag_setting_with_nothing_after_its_group_is_compared() {
        assert!(!has_flag_setting_in_capture(r"a((?im-sx)b)"));
        assert!(!has_flag_setting_in_capture(r"(x((?-i)y))"));
        assert!(!has_flag_setting_in_capture(r"a((?-i)b)*"));
        assert!(!has_flag_setting_in_capture(r"a((?-i)b){2,3}"));
    }

    /// The three shapes the rule must *not* reach: a setting at the head of the
    /// pattern, a scoped span, and a setting inside a non-capturing group.
    #[test]
    fn a_flag_setting_outside_a_capture_is_compared() {
        assert!(!has_flag_setting_in_capture(r"(?i)abc"));
        assert!(!has_flag_setting_in_capture(r"(?i:x)|c"));
        assert!(!has_flag_setting_in_capture(r"(?:(?-i)x)|c"));
        assert!(!has_flag_setting_in_capture(r"(?i)(x)|c"));
    }

    /// A `(` inside a character class opens nothing.
    #[test]
    fn a_parenthesis_in_a_class_is_a_literal() {
        assert!(!has_flag_setting_in_capture(r"[(](?-i)x"));
    }

    #[test]
    fn an_unbounded_repeat_of_a_nullable_body_is_recognised() {
        assert!(has_unbounded_nullable_repeat(r"(?:[ab]??)+a"));
        assert!(has_unbounded_nullable_repeat(r"(?:a?)+b"));
        assert!(has_unbounded_nullable_repeat(r"(?:a*)*b"));
        assert!(has_unbounded_nullable_repeat(r"(?:|a)+b"));
        assert!(has_unbounded_nullable_repeat(r"(?:a??){1,}b"));
        assert!(has_unbounded_nullable_repeat(r"(a|b?)+"));
    }

    /// The rule must leave ordinary loops alone, or it swallows the corpus:
    /// almost every generated pattern has a `*` or a `+` somewhere.
    #[test]
    fn an_ordinary_unbounded_repeat_is_compared() {
        assert!(!has_unbounded_nullable_repeat(r"a+b"));
        assert!(!has_unbounded_nullable_repeat(r"(?:ab)+c"));
        assert!(!has_unbounded_nullable_repeat(r"[ab]*c"));
        assert!(!has_unbounded_nullable_repeat(r"(?:a|bc)+"));
        assert!(!has_unbounded_nullable_repeat(r"\p{Lu}+"));
        assert!(!has_unbounded_nullable_repeat(r"(?:a?){1,3}b"));
    }

    /// A `+` directly after a quantifier is a possessive marker, and reading it
    /// as a second quantifier is how `(?:\p{Ll}+){1,3}` escaped an earlier
    /// scanner in `gen.rs`.
    #[test]
    fn a_possessive_marker_is_not_a_quantifier() {
        assert!(!has_unbounded_nullable_repeat(r"a?+b"));
        assert!(!has_unbounded_nullable_repeat(r"(?:\p{Ll}+){1,3}"));
    }

    /// `*` and `+` are ordinary members inside a character class.
    #[test]
    fn a_quantifier_byte_in_a_class_is_a_literal() {
        assert!(!has_unbounded_nullable_repeat(r"(?:[*+?])a"));
    }

    /// A lookaround consumes nothing, so repeating one repeats a nullable body.
    #[test]
    fn a_repeated_lookaround_is_nullable() {
        assert!(has_unbounded_nullable_repeat(r"(?:(?=a))+b"));
    }

    #[test]
    fn a_backreference_is_recognised_in_every_form() {
        assert!(has_backreference(r"(a)\1"));
        assert!(has_backreference(r"(a)x\9y"));
        assert!(has_backreference(r"(?<n>a)\k<n>"));
        assert!(has_backreference(r"(?<n>a)\k{n}"));
    }

    /// A digit escape inside a class is octal, and `\0` is octal anywhere, so
    /// neither may switch the comparison off.
    #[test]
    fn an_octal_escape_is_not_a_backreference() {
        assert!(!has_backreference(r"[\1]"));
        assert!(!has_backreference(r"[a\1-\7]x"));
        assert!(!has_backreference(r"\0"));
        assert!(!has_backreference(r"a\\1"));
        assert!(!has_backreference(r"\d\w"));
    }

    /// A `]` that closes nothing is a literal, so the scanner must not be left
    /// believing it is inside a class for the rest of the pattern.
    #[test]
    fn a_class_close_without_an_open_does_not_swallow_the_rest() {
        assert!(has_backreference(r"](a)\1"));
    }

    /// All three axes of the rule must be required, or it stops being narrow.
    #[test]
    fn a_caseless_backreference_is_skipped_only_over_a_non_ascii_haystack() {
        let case = |ci| Case {
            pattern: r"(.)\1",
            dialect: "Pcre",
            unicode: true,
            case_insensitive: ci,
            multi_line: false,
            dot_matches_new_line: false,
            swap_greed: false,
            eval: |_| unreachable!(),
            eval_unreduced: |_| unreachable!(),
            eval_unheuristic: |_| unreachable!(),
            forced_backend: None,
            complexity_bound: "Unspecified",
            per_byte_bound_proven: false,
        };
        assert_eq!(
            fancy(&case(true), "\u{1e9e}\u{00df}"),
            Some(Exclusion::CaselessBackreferenceFold)
        );
        assert_eq!(fancy(&case(true), "aA"), None);
        assert_eq!(fancy(&case(false), "\u{1e9e}\u{00df}"), None);
    }

    /// The haystack alone must not switch anything off: a pattern with no
    /// backreference in it is compared over any haystack at all.
    #[test]
    fn a_non_ascii_haystack_alone_is_not_an_exclusion() {
        let case = Case {
            pattern: r"(.)x",
            dialect: "Pcre",
            unicode: true,
            case_insensitive: true,
            multi_line: false,
            dot_matches_new_line: false,
            swap_greed: false,
            eval: |_| unreachable!(),
            eval_unreduced: |_| unreachable!(),
            eval_unheuristic: |_| unreachable!(),
            forced_backend: None,
            complexity_bound: "Unspecified",
            per_byte_bound_proven: false,
        };
        assert_eq!(fancy(&case, "\u{1e9e}\u{00df}"), None);
    }
}
