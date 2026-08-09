//! The character-class model itself: ranges, built-ins, negation and the set
//! operations applied to them.

use super::folding::{ascii_case_variants, case_variants, fold_builtin};
use super::membership::item_contains;

/// A built-in / shorthand character class.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Builtin {
    /// `\d`
    Digit,
    /// `\D`
    NotDigit,
    /// `\w`
    Word,
    /// `\W`
    NotWord,
    /// `\s`
    Space,
    /// `\S`
    NotSpace,
    /// `\d` in ASCII mode (`[0-9]`).
    AsciiDigit,
    /// `\D` in ASCII mode.
    AsciiNotDigit,
    /// `\w` in ASCII mode (`[0-9A-Za-z_]`).
    AsciiWord,
    /// `\W` in ASCII mode.
    AsciiNotWord,
    /// `\s` in ASCII mode (`[ \t\n\r\x0B\x0C]`).
    AsciiSpace,
    /// `\S` in ASCII mode.
    AsciiNotSpace,
    /// `\w` under Python's `re`, which is not the UTS#18 set.
    PythonWord,
    /// `\W` under Python's `re`.
    PythonNotWord,
    /// `\s` under Python's `re`, which adds `\x1c`-`\x1f`.
    PythonSpace,
    /// `\S` under Python's `re`.
    PythonNotSpace,
    /// `\w` under .NET, which is `[\p{L}\p{Mn}\p{Nd}\p{Pc}]`.
    DotNetWord,
    /// `\W` under .NET.
    DotNetNotWord,
    /// `\p{Name}` — a Unicode general category or block name.
    UnicodeCategory(String),
    /// `\P{Name}` — the negation of a Unicode general category or block name.
    NotUnicodeCategory(String),
    /// A union of general categories that no single UCD name spells, as a
    /// build-time category bitmask.
    ///
    /// `\p{javaJavaIdentifierStart}` is `L`, `Nl`, `Sc` and `Pc` together, and
    /// baking that into code-point ranges would be some seven hundred
    /// comparisons per character tested. The mask is one shift and one AND, the
    /// same test [`UnicodeCategory`](Self::UnicodeCategory) resolves to, so a
    /// composite costs exactly what a single category costs.
    CategoryMask(u32),
    /// The complement of [`CategoryMask`](Self::CategoryMask).
    NotCategoryMask(u32),
    /// `\p{Name}` for a boolean Unicode property, resolved at build time to baked
    /// code-point ranges (no runtime Unicode tables).
    CharRanges(Vec<(char, char)>),
    /// `\P{Name}` for a boolean Unicode property (the complement of `CharRanges`).
    NotCharRanges(Vec<(char, char)>),
    /// The case-insensitive closure of `inner`: matches `c` when *any* simple case
    /// variant of `c` is in `inner`. Used for built-ins whose membership cannot be
    /// enumerated cheaply at build time (`\p{Lu}` and friends).
    ///
    /// `negated` is applied *after* the closure, so `\P{Lu}` under `(?i)` is
    /// `!closure(Lu)` rather than `closure(!Lu)`. The two differ: `a` is in
    /// `closure(Lu)` (its uppercase `A` is `Lu`), so `(?i)\P{Lu}` must *not*
    /// match `a`.
    CaseFolded {
        inner: Box<Self>,
        ascii: bool,
        negated: bool,
    },
}

impl Builtin {
    /// The widest UTF-8 encoding, in bytes, of any character this shorthand can
    /// match. Over-estimates; see [`CharClass::max_char_bytes`].
    pub(crate) fn max_char_bytes(&self) -> usize {
        match self {
            // Enumerated and ASCII-only by construction.
            Self::AsciiDigit | Self::AsciiWord | Self::AsciiSpace => 1,
            // Enumerated, so the top of the widest range is the answer.
            Self::CharRanges(ranges) => ranges
                .iter()
                .map(|(_, hi)| hi.len_utf8())
                .max()
                .unwrap_or(0),
            // Everything else is a complement, a Unicode property this crate
            // does not enumerate here, or a case-folded closure over one.
            _ => 4,
        }
    }
}

/// One member of a character class.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum ClassItem {
    /// An inclusive range of code points (a single char is `Range(c, c)`).
    Range(char, char),
    /// A built-in shorthand class.
    Builtin(Builtin),
}

/// A binary set operation between two character classes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum SetOp {
    /// Union — not spelled by any operator, but produced when a nested class
    /// member cannot be flattened into the enclosing one (`[a[^b]]`).
    Union,
    /// `&&` (Rust, Java) — code points in both operands.
    Intersection,
    /// `--` (Rust) and .NET's `-[...]` — code points in the left but not the right.
    Difference,
    /// `~~` (Rust) — code points in exactly one operand.
    SymmetricDifference,
}

/// A character class / set.
///
/// `items` holds the left-most operand and `ops` the sequence of binary set
/// operations applied to it. Every engine that has these operators gives them
/// equal precedence and left associativity, so a flat `Vec` applied in order is
/// the whole story: `[a--b&&c]` is `((a -- b) && c)`.
///
/// Set operations are kept as a tree rather than folded into ranges at parse
/// time because an operand may be a built-in the runtime resolves (`\p{L}`),
/// which has no build-time range set to fold with.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Default)]
pub(crate) struct CharClass {
    /// Whether the whole class is negated (`[^...]`). Negation is outermost:
    /// `[^a-z&&b]` is `!(a-z && b)`.
    pub(crate) negated: bool,
    /// The positive members of the left-most operand.
    pub(crate) items: Vec<ClassItem>,
    /// Binary set operations applied left-to-right to the left-most operand.
    pub(crate) ops: Vec<(SetOp, Self)>,
}

impl CharClass {
    /// An empty (matches nothing) class.
    pub(crate) fn empty() -> Self {
        Self::default()
    }

    /// A class containing a single character.
    pub(crate) fn single(c: char) -> Self {
        Self {
            negated: false,
            items: vec![ClassItem::Range(c, c)],
            ops: Vec::new(),
        }
    }

    /// `.` — any character except line terminators (or any character at all in
    /// dot-matches-new-line mode). In CRLF mode both `\r` and `\n` are excluded;
    /// otherwise the single `line_terminator` character is excluded.
    pub(crate) fn any(
        dot_all: bool,
        crlf: bool,
        line_terminator: char,
        dialect_terminators: &[char],
    ) -> Self {
        if dot_all {
            Self {
                negated: false,
                items: vec![ClassItem::Range('\u{0}', '\u{10FFFF}')],
                ops: Vec::new(),
            }
        } else if crlf {
            // Everything except '\r' and '\n'.
            Self {
                negated: true,
                items: vec![ClassItem::Range('\n', '\n'), ClassItem::Range('\r', '\r')],
                ops: Vec::new(),
            }
        } else if dialect_terminators.is_empty() {
            // Everything except the configured line terminator.
            Self {
                negated: true,
                items: vec![ClassItem::Range(line_terminator, line_terminator)],
                ops: Vec::new(),
            }
        } else {
            // The dialect ends lines at several characters; `.` excludes all of
            // them, plus the configured terminator if it is not already one.
            let mut items: Vec<_> = dialect_terminators
                .iter()
                .map(|&c| ClassItem::Range(c, c))
                .collect();
            if !dialect_terminators.contains(&line_terminator) {
                items.push(ClassItem::Range(line_terminator, line_terminator));
            }
            Self {
                negated: true,
                items,
                ops: Vec::new(),
            }
        }
    }

    /// A class wrapping a single built-in.
    pub(crate) fn builtin(b: Builtin) -> Self {
        Self {
            negated: false,
            items: vec![ClassItem::Builtin(b)],
            ops: Vec::new(),
        }
    }

    /// Add an inclusive range.
    pub(crate) fn push_range(&mut self, lo: char, hi: char) {
        self.items.push(ClassItem::Range(lo, hi));
    }

    /// Add a single character.
    pub(crate) fn push_char(&mut self, c: char) {
        self.items.push(ClassItem::Range(c, c));
    }

    /// Add a built-in.
    pub(crate) fn push_builtin(&mut self, b: Builtin) {
        self.items.push(ClassItem::Builtin(b));
    }

    /// If this class is exactly one literal character (no negation, no builtins,
    /// no set operations), return it. Used by reductions to collapse to `One`.
    pub(crate) fn as_single_char(&self) -> Option<char> {
        if self.negated || self.has_ops() {
            return None;
        }
        let (ClassItem::Range(lo, hi), rest) = self.items.split_first()? else {
            return None;
        };
        if lo != hi {
            return None;
        }
        rest.iter()
            .all(|item| matches!(item, ClassItem::Range(a, b) if a == lo && b == lo))
            .then_some(*lo)
    }

    /// Union `other` into this class, as a nested class member does: `[a[^b]]`.
    ///
    /// A plain positive operand is flattened into `items`, which keeps the common
    /// `[a[bc]d]` case a single flat set that the emitter's fast paths still
    /// recognize. Anything else (negated, or carrying its own operations) has to
    /// stay a distinct operand, so it becomes a `Union` step.
    pub(crate) fn union_with(&mut self, other: Self) {
        if !other.negated && !other.has_ops() {
            self.items.extend(other.items);
        } else {
            self.ops.push((SetOp::Union, other));
        }
    }

    /// Whether any set operation is applied to the left-most operand. Most
    /// optimizations only handle a plain flat set, and use this to bail out.
    /// The widest UTF-8 encoding, in bytes, of any character this class can
    /// match; `0` for a class that matches nothing.
    ///
    /// Over-estimates rather than under-estimates, because the caller sizes a
    /// buffer with it and under-sizing is a wrong answer, not a slow one. A
    /// negated class, or one whose membership is a Unicode property name this
    /// crate does not enumerate, reports the full 4.
    ///
    /// Call this on the *reduced* class the matcher actually compares against.
    /// Case folding and `\p{...}` resolution both widen a class, and a width
    /// taken before either of them and used after would under-estimate.
    pub(crate) fn max_char_bytes(&self) -> usize {
        if self.negated {
            return 4;
        }
        let items = self
            .items
            .iter()
            .map(|item| match item {
                // `len_utf8` is monotonic in the code point, so the top of the
                // range is the widest member of it.
                ClassItem::Range(_, hi) => hi.len_utf8(),
                ClassItem::Builtin(b) => b.max_char_bytes(),
            })
            .max()
            .unwrap_or(0);
        // Intersection and difference can only shrink the left operand, so the
        // left operand's width already bounds them; union and symmetric
        // difference can widen it.
        self.ops
            .iter()
            .filter(|(op, _)| matches!(op, SetOp::Union | SetOp::SymmetricDifference))
            .map(|(_, rhs)| rhs.max_char_bytes())
            .fold(items, usize::max)
    }

    pub(crate) fn has_ops(&self) -> bool {
        !self.ops.is_empty()
    }

    /// Compile-time membership test (used by reductions / constant folding).
    pub(crate) fn contains(&self, c: char) -> bool {
        let mut acc = self.items.iter().any(|it| item_contains(it, c));
        for (op, rhs) in &self.ops {
            let r = rhs.contains(c);
            acc = match op {
                SetOp::Union => acc || r,
                SetOp::Intersection => acc && r,
                SetOp::Difference => acc && !r,
                SetOp::SymmetricDifference => acc != r,
            };
        }
        acc ^ self.negated
    }

    /// Expand the class in place to be case-insensitive, adding case variants of
    /// every literal range. With `ascii` only ASCII letters are folded; otherwise
    /// simple Unicode upper/lower variants are added. Built-ins and set-operation
    /// operands are folded recursively.
    pub(crate) fn fold_case(&mut self, ascii: bool) {
        let mut extra: Vec<ClassItem> = Vec::new();
        for item in &mut self.items {
            match item {
                ClassItem::Range(lo, hi) => {
                    let (lo_u, hi_u) = (*lo as u32, *hi as u32);
                    // Expanding a wide range one code point at a time would cost
                    // more compile time than it is worth, so hand it to the
                    // runtime closure instead. Dropping it silently — which this
                    // did — loses the folding and produces a false negative.
                    // `CaseFolded` tests every variant of the subject character
                    // against `inner`, and `case_variants` includes the character
                    // itself, so the unfolded range is still matched.
                    if hi_u - lo_u > 0x1000 {
                        *item = ClassItem::Builtin(Builtin::CaseFolded {
                            inner: Box::new(Builtin::CharRanges(vec![(*lo, *hi)])),
                            ascii,
                            negated: false,
                        });
                        continue;
                    }
                    for cp in lo_u..=hi_u {
                        if let Some(ch) = char::from_u32(cp) {
                            let variants = if ascii {
                                ascii_case_variants(ch)
                            } else {
                                case_variants(ch)
                            };
                            for v in variants {
                                if v != ch {
                                    extra.push(ClassItem::Range(v, v));
                                }
                            }
                        }
                    }
                }
                ClassItem::Builtin(b) => {
                    if let Some(folded) = fold_builtin(b, ascii) {
                        *b = folded;
                    }
                }
            }
        }
        self.items.extend(extra);
        for (_, rhs) in &mut self.ops {
            rhs.fold_case(ascii);
        }
    }
}
