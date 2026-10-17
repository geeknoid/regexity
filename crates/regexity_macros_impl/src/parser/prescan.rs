//! The capture pre-scan, which numbers capturing groups before parsing.

use std::collections::HashMap;

use crate::dialect::{ClassSetOps, Dialect, DialectProfile};
use crate::regex_options::RegexOptions;

use super::*;

impl Parser {
    pub(super) fn prescan_captures(&mut self) {
        let mut scan = Prescan {
            chars: &self.chars,
            profile: self.profile,
            i: 0,
            num: 0,
            names: &mut self.capture_names,
            flags: ScanFlags {
                extended: self
                    .options
                    .contains(RegexOptions::IGNORE_PATTERN_WHITESPACE),
                explicit_capture: self.options.contains(RegexOptions::EXPLICIT_CAPTURE),
            },
            open: Vec::new(),
            duplicate_name: None,
        };
        scan.run();
        let total = scan.num;
        self.duplicate_name = scan.duplicate_name;
        self.next_capture = total; // store total here temporarily
    }

    pub(super) fn capture_total(&self) -> u32 {
        // Return the count computed during the pre-scan.
        self.capture_count_final
    }
}

/// A second, simplified reading of the same grammar the parser reads.
///
/// Capture numbers have to be known *before* the pattern is parsed: a
/// backreference may name a group that appears later, and `\12` is an octal
/// escape or a backreference depending on how many groups exist. So the pattern
/// is walked once up front to count them.
///
/// That the count comes from a separate walk is a hazard, not a feature.
/// Wherever this simplification disagrees with the parser, capture numbers shift
/// — and because the total also bounds backreferences and disambiguates octal
/// escapes, the disagreement changes *parsing decisions* rather than merely a
/// reported statistic. `parse_with` therefore reconciles the two counts once the
/// real walk finishes, so a divergence is a loud build failure instead of a
/// silently different match. **Anything changed here must keep that assertion
/// satisfied**, which in practice means every construct the parser consumes
/// whole has to be consumed whole here too.
struct Prescan<'a> {
    chars: &'a [char],
    profile: DialectProfile,
    i: usize,
    num: u32,
    names: &'a mut HashMap<String, u32>,
    /// The inline flags in force, of the two that can change what this walk
    /// counts.
    flags: ScanFlags,
    /// One entry per open group, holding the flags to restore at the matching
    /// `)`. Every group restores, scoped `(?flags:…)` and bare `(?x)` alike: a
    /// bare flag applies to the rest of the enclosing group and stops at that
    /// group's close, which is what the parser does.
    open: Vec<OpenGroup>,
    /// The first name declared twice, with the character index of its second
    /// declaration, or `None` if every name is unique.
    ///
    /// Detected here rather than in the parser because this walk has exactly one
    /// place a name is recorded, whereas the parser declares them from four
    /// separate group forms (`(?<n>`, `(?'n'`, `(?P<n>`, and the angle form's
    /// lookbehind sibling) and missing one would reopen the hole.
    duplicate_name: Option<DuplicateName>,
}

/// A capture name declared more than once, and where the second one is.
pub(super) struct DuplicateName {
    pub(super) name: String,
    /// The number the *first* group with this name was given.
    pub(super) first: u32,
    /// The character index of the second declaration's `(`.
    pub(super) at: usize,
}

/// One open group, and what has to be undone when its `)` arrives.
#[derive(Clone, Copy)]
struct OpenGroup {
    /// The flags in force at the group's `(`.
    flags: ScanFlags,
    /// Branch-reset bookkeeping, for a `(?|…)` and nothing else.
    reset: Option<BranchReset>,
}

/// The state a `(?|…)` carries while its alternatives are being scanned.
///
/// Every alternative starts numbering from `base`, and the group as a whole
/// leaves `num` at the widest branch's total. The parser does exactly this in
/// `parse_branch_reset`; the reconciliation in `parse_with` is what stops the
/// two from drifting apart.
#[derive(Clone, Copy)]
struct BranchReset {
    base: u32,
    highest: u32,
}

/// The only two inline flags that can change a capture count.
///
/// Insignificant whitespace cannot change a count, so `x` is tracked purely for
/// whether `#` starts a comment; `n` is tracked because under it a bare `(…)`
/// takes no number at all.
#[derive(Clone, Copy)]
struct ScanFlags {
    extended: bool,
    explicit_capture: bool,
}

// Every method here walks an index over the pattern, so mutating any `self.i +=`
// step to `*=` or `-=` stalls the walk and the scan never terminates — macro
// expansion hangs at build time. Those mutants can only ever time out, never be
// killed, which is the same reason the parser's own cursor walks are skipped.
// The behavioural surface *is* covered: the `capture_prescan` tests exercise all
// four constructs, and `parse_with` reconciles this count against the parser's on
// every single parse the suite performs.
#[cfg_attr(test, mutants::skip)]
impl Prescan<'_> {
    fn run(&mut self) {
        // Assign numbers to capturing groups in the order their opening parens
        // appear, named and unnamed alike.
        while let Some(&c) = self.chars.get(self.i) {
            match c {
                // A `(` inside `\Q...\E` is a literal, not a group. The parser
                // reads the span whole, so the scan must too or the two capture
                // counts diverge and `parse_with` fails the build.
                '\\' if self.profile.literal_quoting
                    && self.chars.get(self.i + 1) == Some(&'Q') =>
                {
                    self.skip_quoted_span();
                }
                // The operand of `\cX` is consumed even when it would otherwise
                // open a group or class, close a scope, or start an x-mode comment.
                '\\' if self.chars.get(self.i + 1) == Some(&'c') => self.i += 3,
                '\\' => self.i += 2,
                '#' if self.flags.extended => self.skip_line_comment(),
                '[' => self.skip_class(),
                '(' => self.open_paren(),
                // A `|` directly inside a branch reset starts the next
                // alternative, which renumbers from the group's base. A `|`
                // anywhere else is an ordinary alternation and changes nothing.
                '|' => {
                    if let Some(group) = self.open.last_mut()
                        && let Some(reset) = group.reset.as_mut()
                    {
                        reset.highest = reset.highest.max(self.num);
                        self.num = reset.base;
                    }
                    self.i += 1;
                }
                ')' => {
                    if let Some(group) = self.open.pop() {
                        self.flags = group.flags;
                        if let Some(reset) = group.reset {
                            self.num = reset.highest.max(self.num);
                        }
                    }
                    self.i += 1;
                }
                _ => self.i += 1,
            }
        }
    }

    /// An open group that is not a branch reset.
    fn plain_group(&self) -> OpenGroup {
        OpenGroup {
            flags: self.flags,
            reset: None,
        }
    }

    /// One past the next `)` at or after `from`, or the end of the pattern.
    fn after_close(&self, from: usize) -> usize {
        let mut i = from;
        while i < self.chars.len() {
            if self.chars[i] == ')' {
                return i + 1;
            }
            i += 1;
        }
        self.chars.len()
    }

    /// Assign a number to the named group opening at `self.i`.
    ///
    /// A name declared twice is the interesting case. Under
    /// [`DialectProfile::shared_duplicate_names`] -- .NET, and only .NET -- the
    /// second declaration takes the *first* one's number and consumes no new
    /// one, so `(?<a>x)(?<a>y)` has one capturing group rather than two. This is
    /// the single place where capture numbering stops being
    /// one-per-opening-paren, and the parser has to make the same choice or the
    /// reconciliation in `parse_with` fails the build.
    ///
    /// Everywhere else a repeat is recorded for `parse_with` to reject, because
    /// a bare map insert would otherwise let the last writer win and silently
    /// take the name away from the earlier group.
    fn number_named_group(&mut self, name: String) {
        if let Some(&first) = self.names.get(&name) {
            if self.profile.shared_duplicate_names {
                return;
            }
            self.num += 1;
            self.names.insert(name.clone(), self.num);
            if self.duplicate_name.is_none() {
                self.duplicate_name = Some(DuplicateName {
                    name,
                    first,
                    at: self.i,
                });
            }
            return;
        }
        self.num += 1;
        self.names.insert(name, self.num);
    }

    /// Skip `\Q...\E` whole, from the `\Q` to past the `\E` or to the end of
    /// the pattern -- the parser accepts an unterminated span, so this must too.
    fn skip_quoted_span(&mut self) {
        self.i += 2; // `\Q`
        while self.i < self.chars.len() {
            if self.chars[self.i] == '\\' && self.chars.get(self.i + 1) == Some(&'E') {
                self.i += 2;
                return;
            }
            self.i += 1;
        }
    }

    fn skip_line_comment(&mut self) {
        while let Some(&c) = self.chars.get(self.i) {
            self.i += 1;
            if c == '\n' {
                break;
            }
        }
    }

    /// Skip a character class whole, so parens inside it are not counted.
    ///
    /// Finding the wrong end is the failure that matters here. Stopping early
    /// leaves the rest of the class being read as pattern, where a `(` becomes a
    /// group the parser never sees — which is why the nesting rules are mirrored
    /// from the real class parser rather than approximated.
    fn skip_class(&mut self) {
        self.i += 1; // '['
        self.skip_class_prefix();
        // ...except in JavaScript, where `[]` and `[^]` are the empty class and
        // its complement, so that `]` *is* the end. Reading it as a member here
        // would swallow the rest of the pattern -- `[^]*?-->|<script(` would end
        // inside the class and the `(` would never be counted.
        if self.profile.empty_classes && self.chars.get(self.i) == Some(&']') {
            self.i += 1;
            return;
        }
        let nesting = matches!(
            self.profile.class_set_ops,
            ClassSetOps::Intersection | ClassSetOps::Full
        );
        let dotnet_sub = self.profile.class_set_ops == ClassSetOps::DotNetSubtraction;
        let mut depth = 1usize;
        while let Some(&c) = self.chars.get(self.i) {
            match c {
                '\\' => self.i += 2,
                '#' if self.profile.dialect == crate::dialect::Dialect::Rust
                    && self.flags.extended =>
                {
                    self.skip_line_comment();
                }
                '[' => {
                    // `[:alpha:]` is a single member wherever it is recognized,
                    // and its `]` must not be read as the end of the class.
                    if let Some(end) = self.posix_end() {
                        self.i = end;
                    } else {
                        if nesting {
                            depth += 1;
                        }
                        self.i += 1;
                        if nesting {
                            self.skip_class_prefix();
                        }
                    }
                }
                // .NET spells subtraction `-[…]`, which nests a class without any
                // of the `&&`-style operators.
                '-' if dotnet_sub && self.chars.get(self.i + 1) == Some(&'[') => {
                    depth += 1;
                    self.i += 2;
                }
                ']' => {
                    self.i += 1;
                    depth -= 1;
                    if depth == 0 {
                        return;
                    }
                }
                _ => self.i += 1,
            }
        }
    }

    fn skip_class_prefix(&mut self) {
        self.skip_class_ws();
        if self.chars.get(self.i) == Some(&'^') {
            self.i += 1;
            self.skip_class_ws();
        }
        let mut leading_dash = false;
        if self.profile.dialect == crate::dialect::Dialect::Rust {
            while self.chars.get(self.i) == Some(&'-') {
                leading_dash = true;
                self.i += 1;
                self.skip_class_ws();
            }
        }
        if !self.profile.empty_classes && !leading_dash && self.chars.get(self.i) == Some(&']') {
            self.i += 1;
        }
    }

    fn skip_class_ws(&mut self) {
        if self.profile.dialect != crate::dialect::Dialect::Rust || !self.flags.extended {
            return;
        }
        loop {
            match self.chars.get(self.i) {
                Some(c) if c.is_whitespace() => self.i += 1,
                Some('#') => self.skip_line_comment(),
                _ => break,
            }
        }
    }

    /// One past the `:]` of a POSIX class starting at the cursor, if there is one.
    fn posix_end(&self) -> Option<usize> {
        if self.chars.get(self.i + 1) != Some(&':') {
            return None;
        }
        let mut i = self.i + 2;
        if self.profile.dialect == Dialect::Rust {
            let negated = self.chars.get(i) == Some(&'^');
            if negated {
                i += 1;
            }
            let (name, end) = scan_until(self.chars, i, ':');
            // Rust falls back to an ordinary nested class for unknown names;
            // skipping to a later `:]` could swallow captures outside that class.
            return (self.chars.get(end) == Some(&':')
                && self.chars.get(end + 1) == Some(&']')
                && super::class::posix_to_builtin(&name, negated).is_some())
            .then_some(end + 2);
        }
        while i + 1 < self.chars.len() {
            if self.chars[i] == ':' && self.chars[i + 1] == ']' {
                return Some(i + 2);
            }
            i += 1;
        }
        None
    }

    fn open_paren(&mut self) {
        // A plain `(` captures. Everything spelled `(?…` has to be classified,
        // and several of those forms are consumed whole rather than opening a
        // body at all — miss one and every `)` after it is misattributed.
        if self.chars.get(self.i + 1) != Some(&'?') {
            // Under `(?n)` a bare `(…)` opens a body but takes no number.
            if !self.flags.explicit_capture {
                self.num += 1;
            }
            self.open.push(self.plain_group());
            self.i += 1;
            return;
        }
        match self.chars.get(self.i + 2) {
            // `(?#…)` is a comment. The parser runs to the first `)` without
            // honouring escapes, so this must not either.
            Some('#') => self.i = self.after_close(self.i + 3),
            // `(?P=name)` is a backreference: no body and no capture.
            Some('P') if self.chars.get(self.i + 3) == Some(&'=') => {
                self.i = self.after_close(self.i + 4);
            }
            // `(?(…)yes|no)`. The outer paren opens a body; the inner one is a
            // condition *reference* rather than a group whenever the parser
            // would read it as one. This is the case the walk used to get wrong:
            // it counted the `(` of `(?(1)…)` as an entire extra group, so every
            // later group was misnumbered and the reported `capture_count` was
            // one too high.
            Some('(') => {
                self.open.push(self.plain_group());
                self.i += 2;
                if let Some(end) = self.condition_reference_end() {
                    self.i = end;
                }
            }
            // Lookahead and atomic groups: a body, but not a capture. The named
            // forms `(?<name>` and `(?'name'` are caught below instead.
            Some('=' | '!' | '>') => {
                self.open.push(self.plain_group());
                self.i += 2;
            }
            // `(?|…)`: a body whose alternatives all number from here.
            Some('|') if self.profile.branch_reset => {
                self.open.push(OpenGroup {
                    flags: self.flags,
                    reset: Some(BranchReset {
                        base: self.num,
                        highest: self.num,
                    }),
                });
                self.i += 3; // `(?|`
            }
            // `(?N)`: a subroutine call. No body and no capture, and it has to
            // be recognized here or the `)` would close a group that was never
            // opened and every later flag would be restored from the wrong one.
            Some(c) if c.is_ascii_digit() && self.profile.subroutine_calls => {
                let mut i = self.i + 2;
                while self.chars.get(i).is_some_and(char::is_ascii_digit) {
                    i += 1;
                }
                if self.chars.get(i) == Some(&')') {
                    self.i = i + 1;
                } else {
                    // Malformed, and the parser will reject it; stepping one
                    // character keeps this walk terminating.
                    self.i += 1;
                }
            }
            _ => {
                if let Some(name) = scan_group_name(self.chars, self.i) {
                    self.number_named_group(name);
                    self.open.push(self.plain_group());
                    self.i += 2;
                } else if self.chars.get(self.i + 2) == Some(&'<') {
                    // `(?<=` / `(?<!`, the lookbehinds.
                    self.open.push(self.plain_group());
                    self.i += 2;
                } else {
                    self.inline_options();
                }
            }
        }
    }

    /// Consume `(?flags:` or `(?flags)`, tracking x-mode across it.
    ///
    /// A bare non-capturing `(?:…)` arrives here too, as the empty-flag case,
    /// which is exactly how the parser reaches it.
    fn inline_options(&mut self) {
        let mut i = self.i + 2;
        let mut flags = self.flags;
        let mut negate = false;
        while let Some(&c) = self.chars.get(i) {
            match c {
                '-' => negate = true,
                'x' => flags.extended = !negate,
                'n' => flags.explicit_capture = !negate,
                c if "imsURua".contains(c) => {}
                _ => break,
            }
            i += 1;
        }
        match self.chars.get(i) {
            // Scoped: the flags apply to the body and are restored at its `)`.
            Some(':') => {
                self.open.push(self.plain_group());
                self.flags = flags;
                self.i = i + 1;
            }
            // Bare: no body, and the flags run to the end of the enclosing group.
            Some(')') => {
                self.flags = flags;
                self.i = i + 1;
            }
            // Malformed, and the parser will reject it, so the count no longer
            // matters. Stepping one character keeps this walk terminating.
            _ => self.i += 1,
        }
    }

    /// One past the `)` closing a conditional's reference, if the cursor is on a
    /// `(` the parser would read as one rather than as an expression.
    ///
    /// Mirrors `try_read_cond_reference`. The one place it can still disagree is
    /// a named reference to a group defined *later* in the pattern: the parser
    /// sees the finished name table and this walk does not. That divergence is
    /// caught by the reconciliation assertion rather than passing silently.
    fn condition_reference_end(&self) -> Option<usize> {
        let start = self.i + 1;
        if self.chars.get(start).is_some_and(char::is_ascii_digit) {
            let mut i = start;
            while self.chars.get(i).is_some_and(char::is_ascii_digit) {
                i += 1;
            }
            return (self.chars.get(i) == Some(&')')).then_some(i + 1);
        }
        let mut name = String::new();
        let mut i = start;
        while let Some(&c) = self.chars.get(i) {
            match c {
                ')' => break,
                '(' | '|' => return None,
                _ => name.push(c),
            }
            i += 1;
        }
        (self.chars.get(i) == Some(&')') && self.names.contains_key(&name)).then_some(i + 1)
    }
}
