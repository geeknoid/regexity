//! The [`Replacer`] trait and `$`-template expansion.

use alloc::string::String;
use alloc::vec::Vec;
use core::str::from_utf8;

use crate::{Captures, Haystack, Sink};

#[inline]
fn advance_cursor(cursor: usize, by: usize) -> usize {
    cursor + by
}

/// A replacement source for [`Regex::replace`](crate::Regex::replace) and friends.
///
/// Either a text template (with `$N`/`$name`/`${name}`/`$0`/`$$` expansion) or a
/// closure computing the replacement from each match's [`Captures`].
///
/// `H` is the haystack kind and defaults to [`str`]. Byte matchers replace with
/// `[u8]` templates, so `&[u8]` and `Vec<u8>` implement `Replacer<[u8]>` exactly as
/// `&str` and `String` implement `Replacer<str>`.
///
/// The output is a [`Sink`] rather than an owned buffer so that one replacer
/// serves both paths: [`Regex::replace_all`](crate::Regex::replace_all) passes
/// the buffer it is building, and the incremental replacer passes the caller's
/// sink. A `$1` template therefore cannot expand to one thing in memory and
/// another over a stream, because it is the same code either way.
pub trait Replacer<H: ?Sized + Haystack = str> {
    /// Append the replacement for `caps` to `dst`.
    fn replace_append<S: Sink<H> + ?Sized>(&mut self, caps: &Captures<'_, H>, dst: &mut S);

    /// The `$`-template this replacer expands, for the drivers that replace
    /// many matches in one call.
    ///
    /// A template is a property of the *call*, not of the match: the drivers use
    /// this to walk it once with [`Template::compile`] rather than once per
    /// match. A replacer that computes its replacement -- a closure -- has no
    /// template and keeps the per-match path.
    ///
    /// Hidden because it is an implementation detail of that sharing, not
    /// something a caller has any use for. It is defaulted, so an outside
    /// implementation of this trait keeps working at the per-match cost.
    #[doc(hidden)]
    fn as_template(&self) -> Option<&H> {
        None
    }

    /// The verbatim replacement when this replacer is already known to contain
    /// no `$` expansion, allowing streaming drivers to skip template scanning
    /// and capture extraction.
    #[doc(hidden)]
    fn as_literal(&self) -> Option<&H> {
        None
    }
}

impl Replacer<str> for &str {
    fn replace_append<S: Sink<str> + ?Sized>(&mut self, caps: &Captures<'_, str>, dst: &mut S) {
        expand_template(*self, caps, dst);
    }

    fn as_template(&self) -> Option<&str> {
        Some(*self)
    }
}

impl Replacer<str> for String {
    fn replace_append<S: Sink<str> + ?Sized>(&mut self, caps: &Captures<'_, str>, dst: &mut S) {
        expand_template(self.as_str(), caps, dst);
    }

    fn as_template(&self) -> Option<&str> {
        Some(self.as_str())
    }
}

impl Replacer<str> for &String {
    fn replace_append<S: Sink<str> + ?Sized>(&mut self, caps: &Captures<'_, str>, dst: &mut S) {
        expand_template(self.as_str(), caps, dst);
    }

    fn as_template(&self) -> Option<&str> {
        Some(self.as_str())
    }
}

impl Replacer<[u8]> for &[u8] {
    fn replace_append<S: Sink<[u8]> + ?Sized>(&mut self, caps: &Captures<'_, [u8]>, dst: &mut S) {
        expand_template(*self, caps, dst);
    }

    fn as_template(&self) -> Option<&[u8]> {
        Some(*self)
    }
}

impl Replacer<[u8]> for Vec<u8> {
    fn replace_append<S: Sink<[u8]> + ?Sized>(&mut self, caps: &Captures<'_, [u8]>, dst: &mut S) {
        expand_template(self.as_slice(), caps, dst);
    }

    fn as_template(&self) -> Option<&[u8]> {
        Some(self.as_slice())
    }
}

impl Replacer<[u8]> for &Vec<u8> {
    fn replace_append<S: Sink<[u8]> + ?Sized>(&mut self, caps: &Captures<'_, [u8]>, dst: &mut S) {
        expand_template(self.as_slice(), caps, dst);
    }

    fn as_template(&self) -> Option<&[u8]> {
        Some(self.as_slice())
    }
}

impl<H, F, T> Replacer<H> for F
where
    H: ?Sized + Haystack,
    F: FnMut(&Captures<'_, H>) -> T,
    T: AsRef<H>,
{
    fn replace_append<S: Sink<H> + ?Sized>(&mut self, caps: &Captures<'_, H>, dst: &mut S) {
        dst.write(self(caps).as_ref());
    }
}

/// One piece of a compiled `$`-template.
///
/// Ranges rather than slices, so that a step is a plain `Copy` value and the
/// template is borrowed exactly once, by the [`Template`] that holds them.
#[derive(Clone, Copy)]
enum Step {
    /// Bytes of the template to copy through, as a `[start, end)` range. A `$$`
    /// is two steps whose ranges abut across the second `$`, which is how the
    /// escape drops one of them without a separate case here.
    Literal(usize, usize),
    /// A group reference resolved when the template was walked. `None` is a
    /// reference that named nothing, which expands to nothing -- resolved here
    /// so that a bad reference costs nothing per match either.
    Group(Option<usize>),
    /// A `$name` whose name is not a number, as a range of the template. Names
    /// are resolved per match because the name table belongs to the captures,
    /// not to the template.
    Named(usize, usize),
}

const INLINE_STEPS: usize = 8;

/// Small-buffer storage for compiled template steps so common templates avoid a
/// heap allocation per `replace_all` call.
enum Steps {
    Inline { buf: [Step; INLINE_STEPS], len: u8 },
    Heap(Vec<Step>),
}

impl Steps {
    #[inline]
    fn new() -> Self {
        Self::Inline {
            buf: [Step::Group(None); INLINE_STEPS],
            len: 0,
        }
    }

    #[inline]
    fn is_empty(&self) -> bool {
        match self {
            Self::Inline { len, .. } => *len == 0,
            Self::Heap(vec) => vec.is_empty(),
        }
    }

    #[inline]
    fn push(&mut self, step: Step) {
        match self {
            Self::Inline { buf, len } if usize::from(*len) < INLINE_STEPS => {
                buf[usize::from(*len)] = step;
                *len += 1;
            }
            _ => self.push_heap(step),
        }
    }

    #[cold]
    #[inline(never)]
    fn push_heap(&mut self, step: Step) {
        match self {
            Self::Inline { buf, len } => {
                let mut vec = Vec::with_capacity(INLINE_STEPS * 2);
                vec.extend_from_slice(&buf[..usize::from(*len)]);
                vec.push(step);
                *self = Self::Heap(vec);
            }
            Self::Heap(vec) => vec.push(step),
        }
    }

    #[inline]
    fn as_slice(&self) -> &[Step] {
        match self {
            Self::Inline { buf, len } => &buf[..usize::from(*len)],
            Self::Heap(vec) => vec.as_slice(),
        }
    }
}

/// A `$`-template walked once, ready to be expanded against many matches.
///
/// `replacen` calls the replacer once per *match*, and the template is the same
/// every time: without this, a 6,000-match `replace_all` rescanned the template
/// 6,000 times, re-running `from_utf8` and `parse::<usize>` on every reference.
/// Compiling costs one walk per call and makes each match a replay of already
/// decided steps.
pub(crate) struct Template<'t, H: ?Sized> {
    text: &'t H,
    /// Empty means "no `$` in the template at all": the whole of `text` is
    /// literal.
    steps: Steps,
}

impl<'t, H: ?Sized + Haystack> Template<'t, H> {
    /// Walk `text` once, deciding every reference in it.
    ///
    /// This is [`expand_template`]'s scanner with the writes replaced by pushes,
    /// and it must stay that way: the two are one behaviour with two schedules,
    /// and `$`-expansion semantics are pinned against the `regex` crate by the
    /// differential corpus.
    pub(crate) fn compile(text: &'t H) -> Self {
        let b = text.as_bytes();
        let mut steps = Steps::new();
        let mut i = 0;
        let mut last = 0;
        while i < b.len() {
            if b[i] == b'$' && i + 1 < b.len() {
                if b[i + 1] == b'$' {
                    steps.push(Step::Literal(last, i + 1));
                    i = advance_cursor(i, 2);
                    last = i;
                    continue;
                }
                if b[i + 1] == b'{'
                    && let Some(close) = b[i + 2..].iter().position(|&c| c == b'}')
                {
                    if last < i {
                        steps.push(Step::Literal(last, i));
                    }
                    steps.push(reference(b, i + 2, i + 2 + close));
                    i = advance_cursor(i, 2 + close + 1);
                    last = i;
                    continue;
                }
                let mut j = i + 1;
                while j < b.len() && (b[j].is_ascii_alphanumeric() || b[j] == b'_') {
                    j = advance_cursor(j, 1);
                }
                if j > i + 1 {
                    if last < i {
                        steps.push(Step::Literal(last, i));
                    }
                    steps.push(reference(b, i + 1, j));
                    i = j;
                    last = i;
                    continue;
                }
            }
            i = advance_cursor(i, 1);
        }
        if !steps.is_empty() && last < b.len() {
            steps.push(Step::Literal(last, b.len()));
        }
        Self { text, steps }
    }

    /// The replacement verbatim when the template contains no `$` expansion.
    pub(crate) fn literal(&self) -> Option<&'t H> {
        self.steps.is_empty().then_some(self.text)
    }
}

impl<H: ?Sized + Haystack> Replacer<H> for Template<'_, H> {
    fn replace_append<S: Sink<H> + ?Sized>(&mut self, caps: &Captures<'_, H>, dst: &mut S) {
        self.expand(caps, dst);
    }

    fn as_literal(&self) -> Option<&H> {
        self.literal()
    }
}

impl<H: ?Sized + Haystack> Template<'_, H> {
    /// Append this template's expansion of `caps` to `dst`.
    ///
    /// `#[inline]` because this is the per-match body of every `replace*` call
    /// and the scanner it replaces was inlined there: left out of line it costs
    /// about ten instructions a match, which measured 10.6% on
    /// `surface/replace-all` -- more than the rescan it removes.
    #[expect(
        clippy::inline_always,
        reason = "measured: the per-match body of every replace"
    )]
    #[inline(always)]
    pub(crate) fn expand<S: Sink<H> + ?Sized>(&self, caps: &Captures<'_, H>, dst: &mut S) {
        if self.steps.is_empty() {
            dst.write(self.text);
            return;
        }
        for step in self.steps.as_slice() {
            match *step {
                Step::Literal(a, z) => {
                    dst.write(self.text.slice(a, z));
                }
                Step::Group(Some(n)) => {
                    if let Some(t) = caps.text(n) {
                        dst.write(t);
                    }
                }
                Step::Group(None) => {}
                Step::Named(a, z) => {
                    // `compile` only builds this from a key that parsed as UTF-8
                    // and not as a number.
                    let bytes = self.text.as_bytes();
                    if let Ok(name) = from_utf8(&bytes[a..z])
                        && let Some(t) = caps.name_text(name)
                    {
                        dst.write(t);
                    }
                }
            }
        }
    }
}

/// Decide what `key[a..z]` refers to, once.
///
/// A key that is not valid UTF-8 cannot name a group, and a key that parses as a
/// number is that group whether or not the pattern has it -- both settled here
/// rather than per match.
fn reference(b: &[u8], a: usize, z: usize) -> Step {
    let Ok(key) = from_utf8(&b[a..z]) else {
        return Step::Group(None);
    };
    match key.parse::<usize>() {
        Ok(n) => Step::Group(Some(n)),
        Err(_) => Step::Named(a, z),
    }
}

/// Expand a `$`-template against `caps`, appending to `dst`. Recognizes `$N`,
/// `$name`, `${N}`, `${name}`, `$0` (whole match), and `$$` (a literal `$`).
///
/// Unbraced references take the longest run of `[0-9A-Za-z_]`, matching the
/// `regex` crate; unknown groups expand to nothing.
///
/// Literal stretches are copied as whole slices rather than character by
/// character, which is what lets one implementation serve both `str` and `[u8]`
/// templates: every position this cuts at holds an ASCII `$`, hence is always a
/// character boundary.
pub(crate) fn expand_template<H: ?Sized + Haystack, S: Sink<H> + ?Sized>(
    template: &H,
    caps: &Captures<'_, H>,
    dst: &mut S,
) {
    let b = template.as_bytes();
    let mut i = 0;
    // Start of the literal run not yet copied to `dst`.
    let mut last = 0;
    while i < b.len() {
        if b[i] == b'$' && i + 1 < b.len() {
            if b[i + 1] == b'$' {
                // Copy through the first `$`, dropping the second.
                dst.write(template.slice(last, i + 1));
                i = advance_cursor(i, 2);
                last = i;
                continue;
            }
            if b[i + 1] == b'{'
                && let Some(close) = b[i + 2..].iter().position(|&c| c == b'}')
            {
                dst.write(template.slice(last, i));
                append_group(caps, &b[i + 2..i + 2 + close], dst);
                i = advance_cursor(i, 2 + close + 1);
                last = i;
                continue;
            }
            // `$name` / `$N` — the longest run of `[0-9A-Za-z_]`, as the `regex`
            // crate does. The name is looked up as a group number first, then as
            // a group name, so `$1a` is the (unknown) name "1a" rather than group
            // 1 followed by a literal `a`. A `$` with no name after it is literal.
            let mut j = i + 1;
            while j < b.len() && (b[j].is_ascii_alphanumeric() || b[j] == b'_') {
                j = advance_cursor(j, 1);
            }
            if j > i + 1 {
                dst.write(template.slice(last, i));
                append_group(caps, &b[i + 1..j], dst);
                i = j;
                last = i;
                continue;
            }
        }
        i = advance_cursor(i, 1);
    }
    dst.write(template.slice(last, b.len()));
}

/// Append the text of the group referenced by `key` (a number or a name).
///
/// Group names come from the pattern and are always UTF-8, so a key that is not
/// valid UTF-8 cannot name a group and expands to nothing.
fn append_group<H: ?Sized + Haystack, S: Sink<H> + ?Sized>(
    caps: &Captures<'_, H>,
    key: &[u8],
    dst: &mut S,
) {
    let Ok(key) = from_utf8(key) else {
        return;
    };
    let text = if let Ok(n) = key.parse::<usize>() {
        caps.text(n)
    } else {
        caps.name_text(key)
    };
    if let Some(t) = text {
        dst.write(t);
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::String;
    use alloc::vec::Vec;

    use super::{Template, expand_template};
    use crate::Captures;

    /// The two expanders are one behaviour with two schedules: `expand_template`
    /// walks the template per match, `Template` walks it once and replays. They
    /// are separate code, so pin them against each other over every shape of
    /// reference the scanner distinguishes -- a drift in either is a change in
    /// `$`-expansion, which is pinned to the `regex` crate's semantics.
    #[test]
    fn the_compiled_template_expands_exactly_as_the_scanner_does() {
        fn name_index(n: &str) -> Option<usize> {
            match n {
                "word" => Some(1),
                "rest" => Some(2),
                _ => None,
            }
        }
        let haystack = "abcdef";
        let caps = Captures::from_spans(
            2,
            [Some((0, 3)), Some((3, 6))].into_iter(),
            name_index,
            haystack,
        );
        let templates = [
            "",
            "no references here",
            "$",
            "$$",
            "a$$b",
            "$1",
            "$0",
            "$2$1",
            "${1}",
            "${1}a",
            "$1a",
            "$word",
            "${word}",
            "$rest-$word",
            "$9",
            "${9}",
            "$nosuch",
            "${nosuch}",
            "${",
            "${}",
            "$_",
            "x${1}y$2z",
            "$01",
            "a$1b$2c$word-d$$e$1f$2g$rest!",
        ];
        for t in templates {
            let mut scanned = String::new();
            expand_template(t, &caps, &mut scanned);
            let mut compiled = String::new();
            Template::compile(t).expand(&caps, &mut compiled);
            assert_eq!(compiled, scanned, "template {t:?}");
        }
    }

    /// The same, for a `[u8]` haystack, where a reference may be bytes that are
    /// not UTF-8 at all and so can name nothing.
    #[test]
    fn the_compiled_template_expands_byte_templates_the_same_way() {
        fn name_index(n: &str) -> Option<usize> {
            (n == "word").then_some(1)
        }
        let haystack: &[u8] = b"abcdef";
        // Two spans: the whole match and group 1, so that `$1` and `$word` have
        // something to find and a template that resolved them wrongly would show.
        let caps = Captures::from_spans(
            2,
            [Some((0, 6)), Some((0, 3))].into_iter(),
            name_index,
            haystack,
        );
        let templates: [&[u8]; 5] = [b"$1", b"$word", b"$\xff\xfe", b"${\xff}", b"a$$b$1"];
        for t in templates {
            let mut scanned: Vec<u8> = Vec::new();
            expand_template(t, &caps, &mut scanned);
            let mut compiled: Vec<u8> = Vec::new();
            Template::compile(t).expand(&caps, &mut compiled);
            assert_eq!(compiled, scanned, "template {t:?}");
        }
    }
}
