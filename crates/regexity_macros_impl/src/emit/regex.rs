//! Emission of a single matcher type: the context it needs and the assembly of
//! the whole type, including the pure-literal-set fast path.

use std::collections::{HashMap, HashSet};

use proc_macro2::{Ident, Literal, Span, TokenStream};
use quote::{format_ident, quote};

use crate::ast::{INFINITE, LoopKind, Node, SingleUnit};
use crate::char_class::CharClass;
use crate::dfa::CompiledDfa;
use crate::dialect::UnsetBackref;

use super::*;

/// Internal emit context: the caller-settable codegen fields combined with state
/// derived from the parsed pattern (capture metadata and match direction). Built by
/// `RegexBuilder::build` and consumed by the emitter; not part of the public API.
pub(crate) struct EmitContext {
    /// The name of the generated matcher type/struct.
    pub(crate) type_name: String,
    /// The original pattern string (for `Regex::as_str`).
    pub(crate) pattern: String,
    /// Visibility of the generated type.
    pub(crate) visibility: TokenStream,
    /// Outer attributes to place on the generated type.
    pub(crate) attributes: TokenStream,
    /// Path to the runtime crate.
    pub(crate) runtime_path: TokenStream,
    /// Number of capture groups (excluding group 0). Derived from the pattern.
    pub(crate) capture_count: u32,
    /// Capture name → 1-based number. Derived from the pattern.
    pub(crate) capture_names: HashMap<String, u32>,
    /// Whether matching proceeds right-to-left. Derived from the options.
    pub(crate) right_to_left: bool,
    /// The byte that terminates a line for `^`/`$`/`.` (default `\n`).
    pub(crate) line_terminator: u8,
    /// What a backreference to a non-participating group does; comes from the
    /// dialect profile.
    pub(crate) unset_backref: UnsetBackref,
    /// Whether the matcher searches `[u8]` haystacks rather than `&str`.
    pub(crate) bytes: bool,
    /// Whether the emit stage may choose search heuristics -- prefilters, the
    /// reverse inner-literal walk, the trailing class-pair anchor, start
    /// analysis and leading-run fusion. `false` attempts every candidate
    /// position in order, which must not change any answer.
    pub(crate) heuristics: bool,
    /// Retention bounds to publish, when the matcher was built with `push`.
    /// `None` emits nothing, so a non-push matcher is unchanged.
    pub(crate) push: Option<PushBounds>,
    /// The DFA tables, when the tier accepted the pattern.
    ///
    /// Built from the tree *as parsed* rather than from the reduced one, so it
    /// arrives here rather than being computed here: after the atomicity pass a
    /// compiler-derived atomic loop is indistinguishable from one the user
    /// wrote, and only the latter changes the language the pattern describes.
    ///
    /// `Some` means the tables exist, not that they will be used --
    /// [`emit_regex_reporting`] still decides whether a table walk beats what
    /// the emitter would otherwise produce.
    pub(crate) dfa: Option<Box<CompiledDfa>>,
}

#[cfg(test)]
impl EmitContext {
    /// A context with the fields no test cares about already filled in, so a
    /// test that varies one of them says so with struct-update syntax rather
    /// than restating the other eleven.
    ///
    /// Test-only on purpose: the production builders derive every field from the
    /// pattern and the options, and a default would let a future one silently
    /// skip a field it was supposed to compute.
    pub(crate) fn for_test(type_name: &str, pattern: &str) -> Self {
        Self {
            type_name: type_name.into(),
            pattern: pattern.into(),
            visibility: quote! { pub },
            attributes: TokenStream::new(),
            runtime_path: quote! { ::regexity },
            capture_count: 0,
            capture_names: HashMap::new(),
            right_to_left: false,
            line_terminator: b'\n',
            unset_backref: UnsetBackref::Fail,
            bytes: false,
            heuristics: true,
            push: None,
            dfa: None,
        }
    }
}

/// How much input a push caller has to retain, in bytes.
///
/// Both are hard compile-time constants: `push` rejects any pattern whose
/// widths are not statically known, so there is no approximation here and no
/// runtime growth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PushBounds {
    /// Maximum bytes a single match can span.
    pub(crate) max_match_len: usize,
    /// Maximum bytes before a match start that assertions can still read.
    pub(crate) max_lookbehind: usize,
}

/// Working room the window keeps on top of what it must retain, expressed as a
/// multiple of the retention.
///
/// A trim leaves `retention` bytes behind, and the next scan re-examines all of
/// them, so a window of `retention * (1 + REUSE)` re-scans each byte about
/// `1 + 1/REUSE` times. At `REUSE = 1` — which is what a headroom equal to the
/// retention amounts to — that is *two* scans of every byte pushed, and it
/// showed up as the whole of the streaming-versus-whole-buffer gap.
const PUSH_REUSE: usize = 16;

/// Floor on the working room, so that tiny patterns still get a window worth
/// filling rather than one sized in tens of bytes.
const PUSH_MIN_HEADROOM: usize = 1024;

/// Ceiling on the whole window, because it is an inline field of the pusher and
/// a pattern with a large bounded repeat would otherwise make that type
/// enormous. Above this the re-scan tax comes back, but a match that long is
/// rare and the memory bound matters more.
const PUSH_MAX_WINDOW: usize = 16 * 1024;

impl PushBounds {
    /// Bytes that must survive a trim: the match window plus its leading context.
    pub(crate) const fn retention(self) -> usize {
        self.max_match_len + self.max_lookbehind
    }

    /// Size of the inline window.
    ///
    /// A trim leaves at most `retention` bytes, plus up to three more when the
    /// cut is walked back to a character boundary. Everything above that is
    /// room for new input, and the more of it there is the fewer times each
    /// pushed byte is scanned — see [`PUSH_REUSE`].
    pub(crate) const fn window(self) -> usize {
        let r = self.retention();
        let scaled = r * PUSH_REUSE;
        let headroom = if scaled > PUSH_MIN_HEADROOM {
            scaled
        } else {
            PUSH_MIN_HEADROOM
        };
        let want = r + 3 + headroom;
        if want > PUSH_MAX_WINDOW {
            // Still leave room for at least one full retention of new input, so
            // a push always makes progress however large the retention is.
            let floor = 2 * r + 3;
            if floor > PUSH_MAX_WINDOW {
                floor
            } else {
                PUSH_MAX_WINDOW
            }
        } else {
            want
        }
    }
}

/// Build the `&[Option<&str>]` capture-names table (indexed by group number; index
/// 0 is the whole match, always `None`).
/// A `&'static [char]` literal for a dialect's line-terminator set.
pub(super) fn char_slice(chars: &[char]) -> TokenStream {
    let chars = chars.iter().copied().map(Literal::character);
    quote! { &[#(#chars),*] }
}

pub(super) fn capture_names_array(capture_count: u32, names: &HashMap<String, u32>) -> TokenStream {
    let ngroups = capture_count as usize + 1;
    let mut by_index: Vec<Option<&str>> = vec![None; ngroups];
    for (name, &num) in names {
        if (num as usize) < ngroups {
            by_index[num as usize] = Some(name.as_str());
        }
    }
    let entries = by_index.iter().map(|o| {
        if let Some(s) = o {
            quote! { ::core::option::Option::Some(#s) }
        } else {
            quote! { ::core::option::Option::None }
        }
    });
    quote! { &[ #( #entries ),* ] }
}

/// Emit the `impl Regex for #type_ident` block as a single invocation of the
/// runtime's `impl_regex!`.
///
/// The block is the same for every matcher bar the haystack type, the direction
/// and which helper answers `count`, so it lives in the runtime as a
/// `macro_rules!` rather than being re-emitted here per pattern. That is worth
/// about 2.4 KB of token stream per matcher, all of which otherwise crosses the
/// proc-macro bridge and is re-parsed by rustc for every pattern in the build.
///
/// `shape` selects the arm: `@ltr`, `@rtl` or `@set`. The matcher's `#module`
/// must expose `run_from`, `set` (for literal sets only), `NCAPS`, `NGROUPS`,
/// `PATTERN` and `CAPTURE_NAMES`, plus `name_index` when `named`.
pub(super) fn emit_regex_impl(
    type_ident: &Ident,
    rt: &TokenStream,
    module: &Ident,
    shape: RegexImplShape,
    bytes: bool,
    named: bool,
) -> TokenStream {
    // Byte matchers implement `Regex<[u8]>`; text matchers keep the default `str`
    // parameter, so existing `impl Regex for X` call sites are unchanged. Byte mode
    // also steps empty matches by one byte rather than one character.
    let (hay, utf8) = if bytes {
        (quote! { [u8] }, quote! { false })
    } else {
        (quote! { str }, quote! { true })
    };
    // Only a matcher that has named groups emits a resolver; the rest omit the
    // argument and inherit the runtime's always-missing one.
    let names = if named {
        quote! { , #module::name_index }
    } else {
        TokenStream::new()
    };
    match shape {
        RegexImplShape::Forward => {
            quote! { #rt::impl_regex!(@ltr #type_ident, #module, #hay, #utf8 #names); }
        }
        RegexImplShape::ForwardPrefilter => {
            quote! { #rt::impl_regex!(@ltr_prefilter #type_ident, #module, #hay, #utf8 #names); }
        }
        RegexImplShape::ForwardMemo => {
            quote! { #rt::impl_regex!(@ltr_memo #type_ident, #module, #hay, #utf8 #names); }
        }
        RegexImplShape::ForwardSpan => {
            quote! { #rt::impl_regex!(@ltr_span #type_ident, #module, #hay, #utf8 #names); }
        }
        RegexImplShape::ForwardSpanMemo => {
            quote! { #rt::impl_regex!(@ltr_span_memo #type_ident, #module, #hay, #utf8 #names); }
        }
        RegexImplShape::Backward => {
            quote! { #rt::impl_regex!(@rtl #type_ident, #module, #hay, #utf8 #names); }
        }
        RegexImplShape::LiteralSet => {
            quote! { #rt::impl_regex!(@set #type_ident, #module, #hay); }
        }
    }
}

/// Emit the companion push type, or nothing when the matcher was not built with
/// `push`.
///
/// `regex!(Date, ..., push)` generates `Date` exactly as it would without the
/// flag, plus a type that owns a fixed-size window and implements [`Push`].
/// Emitting a separate type rather than adding methods to `Date` keeps the
/// matcher itself a zero-sized unit struct, and keeps the push API off matchers
/// that were never compiled for it.
///
/// That type is *not* introduced into the caller's namespace under a name they
/// did not write. It is a `#[doc(hidden)]` sibling item reached through
/// `Pushable`, so `Date::pusher()` is the constructor and
/// `<Date as Pushable>::Pusher` is the name when one is needed. A caller who
/// writes one name gets one name, and a user type called `DatePush` no longer
/// collides with the macro's output.
///
/// The algorithm lives in the runtime's `Window`, so what is emitted per pattern
/// is a wrapper plus four constants rather than a copy of the engine. That holds
/// for searching, replacing and splitting alike: all three are `Window` methods,
/// and the wrapper forwards to them. Emitting
/// nothing at all when the flag is absent is what keeps a non-push matcher
/// byte-identical to what it was before push matching existed.
///
/// [`Push`]: https://docs.rs/regexity/latest/regexity/trait.Push.html
pub(super) fn emit_push_type(
    type_ident: &Ident,
    visibility: &TokenStream,
    rt: &TokenStream,
    bytes: bool,
    push: Option<PushBounds>,
) -> TokenStream {
    let Some(b) = push else {
        return TokenStream::new();
    };
    let hay = if bytes {
        quote! { [u8] }
    } else {
        quote! { str }
    };
    // Not a module: `regex!` is often invoked inside a function body, and a
    // `mod` declared there cannot see the matcher type next to it — `super::`
    // resolves to the enclosing module, not the function. So the pusher is a
    // sibling item with a reserved-looking name the caller would never write,
    // reached through `Pushable` rather than by that name.
    let push_ident = format_ident!("__RegexityPusher{type_ident}");
    let (max_match_len, max_lookbehind) = (b.max_match_len, b.max_lookbehind);
    let retention = b.retention();
    let window = b.window();
    // Built as separate `#[doc]` lines rather than one string with embedded
    // newlines: a continued string literal leaves the source indentation in the
    // text, and four leading spaces make Markdown treat the prose as a code
    // block, which rustdoc then tries to run as a doctest.
    let doc_summary = format!(
        " Pushes blocks of input at [`{type_ident}`], reporting matches as they become certain."
    );
    let doc_detail = concat!(
        " Generated by the `push` flag. Construct it with `pusher()` from",
        " [`Pushable`](regexity::Pushable); it is `<Name as Pushable>::Pusher` when you need to",
        " name the type."
    );
    let doc_size = format!(
        " Its entire memory footprint is a {window}-byte inline window; it never allocates."
    );

    let gen_attr = generated_code_attr();
    // The pusher takes the caller's visibility because it appears in a public
    // trait impl (`Pushable::Pusher`) and would otherwise be a private type in
    // a public interface. `#[doc(hidden)]` keeps it out of their rustdoc, since
    // the name is an implementation detail they are not meant to use.
    quote! {
        #[doc = #doc_summary]
        #[doc = ""]
        #[doc = #doc_detail]
        #[doc = ""]
        #[doc = #doc_size]
        #gen_attr
        #[doc(hidden)]
        #visibility struct #push_ident(#rt::Window<#type_ident, #hay, #window, #max_match_len, #max_lookbehind>);

        #gen_attr
        impl ::core::fmt::Debug for #push_ident {
                fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                    ::core::fmt::Debug::fmt(&self.0, f)
                }
            }

        #gen_attr
        impl ::core::default::Default for #push_ident {
                fn default() -> Self {
                    Self(#rt::Window::new(#type_ident))
                }
            }

        #gen_attr
        impl #rt::Push<#hay> for #push_ident {
            const MAX_MATCH_LEN: usize = #max_match_len;
            const MAX_LOOKBEHIND: usize = #max_lookbehind;
            const RETENTION: usize = #retention;
            const WINDOW: usize = #window;

            fn push<F: ::core::ops::FnMut(#rt::PushMatch<'_, #hay>)>(
                &mut self,
                block: &#hay,
                on_match: F,
            ) {
                self.0.push(block, on_match);
            }

            fn finish<F: ::core::ops::FnMut(#rt::PushMatch<'_, #hay>)>(&mut self, on_match: F) {
                self.0.finish(on_match);
            }

            fn push_replace<P: #rt::Replacer<#hay>, S: #rt::Sink<#hay> + ?::core::marker::Sized>(
                &mut self,
                block: &#hay,
                replacement: &mut P,
                out: &mut S,
            ) {
                self.0.push_replace(block, replacement, out);
            }

            fn finish_replace<P: #rt::Replacer<#hay>, S: #rt::Sink<#hay> + ?::core::marker::Sized>(
                &mut self,
                replacement: &mut P,
                out: &mut S,
            ) {
                self.0.finish_replace(replacement, out);
            }

            fn push_split<S: #rt::Sink<#hay> + ?::core::marker::Sized>(&mut self, block: &#hay, out: &mut S) {
                self.0.push_split(block, out);
            }

            fn finish_split<S: #rt::Sink<#hay> + ?::core::marker::Sized>(&mut self, out: &mut S) {
                self.0.finish_split(out);
            }

            fn position(&self) -> u64 {
                self.0.position()
            }

            fn reset(&mut self) {
                self.0.reset();
            }
        }

        #gen_attr
        impl #rt::Pushable<#hay> for #type_ident {
            type Pusher = #push_ident;
        }
    }
}

/// Which arm of the runtime's `impl_regex!` a matcher needs.
#[derive(Clone, Copy)]
pub(super) enum RegexImplShape {
    /// The general forward engine.
    Forward,
    /// A forward engine that checks its start prefilter before capture recovery.
    ForwardPrefilter,
    /// A capture-free forward engine whose count path shares failure memoization.
    ForwardMemo,
    /// A forward engine with a cheaper whole-span path than capture recovery.
    ForwardSpan,
    /// A large forward span engine whose count path retains failure memoization.
    ForwardSpanMemo,
    /// The general reverse engine, which also sets `Regex::RIGHT_TO_LEFT`.
    Backward,
    /// A pure literal alternation, which counts matches through its literal set.
    LiteralSet,
}

/// Whether `c` matches a different character when ASCII case is folded.
///
/// A caseless character such as `1` or `-` reads the same in either mode, so it
/// constrains nothing and must not be allowed to force a decision in
/// [`pure_literal`].
fn has_case_variant(c: char) -> bool {
    c.is_ascii_alphabetic() || c.to_lowercase().ne(c.to_uppercase())
}

/// The case sensitivity a run of plain literal characters demands: `Some(false)`
/// if at least one of them would read differently when folded, `None` if they are
/// all caseless and so compatible with either mode.
fn literal_sensitivity(s: &str) -> Option<bool> {
    s.chars().any(has_case_variant).then_some(false)
}

/// Return the whole node as a plain literal, plus the case sensitivity it
/// demands: `Some(true)` case-insensitive, `Some(false)` case-sensitive, `None`
/// when every character is caseless and either mode would do.
///
/// Returns `None` for the whole node if any part is non-literal, or if the parts
/// disagree about case: `(?i)a(?-i)bc` is a literal string, but no *single*
/// case-folding flag describes it, and pretending otherwise makes a literal-set
/// matcher report `"ABC"` as a match.
fn pure_literal_parts(node: &Node) -> Option<(String, Option<bool>)> {
    match node {
        Node::One(c) => Some((c.to_string(), literal_sensitivity(&c.to_string()))),
        Node::Multi(s) => Some((s.clone(), literal_sensitivity(s))),
        Node::Set(cc) => set_as_case_pair(cc).map(|c| (c.to_string(), Some(true))),
        Node::Atomic(child) => pure_literal_parts(child),
        Node::Concatenate(v) => {
            let mut out = String::new();
            let mut ci: Option<bool> = None;
            for n in v {
                let (s, c) = pure_literal_parts(n)?;
                out.push_str(&s);
                match (ci, c) {
                    (Some(a), Some(b)) if a != b => return None,
                    (None, c) => ci = c,
                    _ => {}
                }
            }
            if out.is_empty() {
                None
            } else {
                Some((out, ci))
            }
        }
        _ => None,
    }
}

/// Return the whole node as a plain literal plus case-folding flag, or `None` if
/// any part is non-literal or the parts disagree about case.
#[cfg_attr(
    not(test),
    allow(dead_code, reason = "directly exercises literal recognition tests")
)]
pub(super) fn pure_literal(node: &Node) -> Option<(String, bool)> {
    pure_literal_parts(node).map(|(s, ci)| (s, ci.unwrap_or(false)))
}

/// Return uniform-sensitivity literal alternatives for direct Aho-Corasick/Teddy
/// matching, or `None` when verification would be needed.
pub(super) fn as_pure_literal_set(root: &Node) -> Option<(Vec<String>, bool)> {
    const MAX_LITERAL_EXPANSION: usize = 4_096;

    fn merge_sensitivity(a: Option<bool>, b: Option<bool>) -> Option<Option<bool>> {
        match (a, b) {
            (Some(x), Some(y)) if x != y => None,
            (None, value) | (value, None) => Some(value),
            (value, _) => Some(value),
        }
    }

    fn expand(node: &Node, limit: usize) -> Option<Vec<(String, Option<bool>)>> {
        fn repeated(
            base: &[(String, Option<bool>)],
            min: u32,
            max: u32,
            kind: LoopKind,
            limit: usize,
        ) -> Option<Vec<(String, Option<bool>)>> {
            if max == INFINITE || (kind == LoopKind::Atomic && min != max) {
                return None;
            }
            let min = usize::try_from(min).ok()?;
            let max = usize::try_from(max).ok()?;
            if max > limit {
                return None;
            }
            let mut by_count = vec![vec![(String::new(), None)]];
            for _ in 0..max {
                let previous = by_count.last()?;
                if previous.len().checked_mul(base.len())? > limit {
                    return None;
                }
                let mut next = Vec::with_capacity(previous.len() * base.len());
                for (left_text, left_ci) in previous {
                    for (right_text, right_ci) in base {
                        let ci = merge_sensitivity(*left_ci, *right_ci)?;
                        let mut text = String::with_capacity(left_text.len() + right_text.len());
                        text.push_str(left_text);
                        text.push_str(right_text);
                        next.push((text, ci));
                    }
                }
                by_count.push(next);
            }
            let counts: Box<dyn Iterator<Item = usize>> = if kind == LoopKind::Lazy {
                Box::new(min..=max)
            } else {
                Box::new((min..=max).rev())
            };
            let mut out = Vec::new();
            for count in counts {
                if out.len().checked_add(by_count[count].len())? > limit {
                    return None;
                }
                out.extend(by_count[count].iter().cloned());
            }
            Some(out)
        }

        if let Some(literal) = pure_literal_parts(node) {
            return Some(vec![literal]);
        }
        match node {
            Node::Empty => Some(vec![(String::new(), None)]),
            Node::SingleLoop {
                unit,
                min,
                max,
                kind,
            } => {
                let unit = match unit {
                    SingleUnit::One(c) => Node::One(*c),
                    SingleUnit::Set(cc) => Node::Set(cc.clone()),
                    SingleUnit::Notone(_) => return None,
                };
                let base = vec![pure_literal_parts(&unit)?];
                repeated(&base, *min, *max, *kind, limit)
            }
            Node::Loop {
                child,
                min,
                max,
                kind,
            } => {
                let base = expand(child, limit)?;
                repeated(&base, *min, *max, *kind, limit)
            }
            Node::Alternate(branches) => {
                let mut out = Vec::new();
                for branch in branches {
                    let expanded = expand(branch, limit)?;
                    if out.len().checked_add(expanded.len())? > limit {
                        return None;
                    }
                    out.extend(expanded);
                }
                Some(out)
            }
            Node::Concatenate(children) => {
                let mut out = vec![(String::new(), None)];
                for child in children {
                    let right = expand(child, limit)?;
                    if out.len().checked_mul(right.len())? > limit {
                        return None;
                    }
                    let mut product = Vec::with_capacity(out.len() * right.len());
                    for (left_text, left_ci) in &out {
                        for (right_text, right_ci) in &right {
                            let ci = merge_sensitivity(*left_ci, *right_ci)?;
                            let mut text =
                                String::with_capacity(left_text.len() + right_text.len());
                            text.push_str(left_text);
                            text.push_str(right_text);
                            product.push((text, ci));
                        }
                    }
                    out = product;
                }
                Some(out)
            }
            _ => None,
        }
    }

    let expanded = expand(root, MAX_LITERAL_EXPANSION)?;
    let mut lits = Vec::with_capacity(expanded.len());
    let mut demanded_ci = None;
    for (literal, sensitivity) in expanded {
        demanded_ci = merge_sensitivity(demanded_ci, sensitivity)?;
        lits.push(literal);
    }
    // An empty literal would match at every position, so a literal-set matcher built
    // from it degenerates into a zero-width scan; reject it so callers fall back to
    // the general engine instead of emitting a non-terminating matcher.
    if lits.iter().any(String::is_empty) {
        return None;
    }
    Some((lits, demanded_ci.unwrap_or(false)))
}

/// Emit a pure-literal-alternation matcher backed by `LiteralSet`; search results
/// are exact, so no separate verification is needed.
pub(super) fn emit_literal_set(literals: &[String], ci: bool, opts: &EmitContext) -> TokenStream {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let rt = &opts.runtime_path;
    let lits = literals.iter().map(|s| Literal::string(s));
    // Case-sensitive sets use Aho-Corasick/Teddy. Case-insensitive sets prefer
    // ci-Teddy when eligible, otherwise case-variant Teddy plus inline verification.
    let ci_teddy_ok =
        ci && (5..=8).contains(&literals.len()) && literals.iter().all(|s| s.len() >= 3);
    let lits2 = literals.iter().map(|s| Literal::string(s));
    let (set_ty, set_new) = if ci_teddy_ok {
        (
            quote! { #rt::CiTeddy },
            quote! { #rt::CiTeddy::new(&[ #( #lits ),* ]).expect("ci-teddy buildable") },
        )
    } else if ci {
        (
            quote! { #rt::CiLiteralSet },
            quote! { #rt::CiLiteralSet::new(&[ #( #lits2 ),* ]) },
        )
    } else {
        (
            quote! { #rt::LiteralSet },
            quote! { #rt::LiteralSet::new(&[ #( #lits2 ),* ], false) },
        )
    };

    let regex_impl = emit_regex_impl(
        &type_ident,
        rt,
        &module,
        RegexImplShape::LiteralSet,
        opts.bytes,
        false,
    );
    let push_type = emit_push_type(&type_ident, vis, rt, opts.bytes, opts.push);
    let pattern_lit = &opts.pattern;
    let capture_names = capture_names_array(opts.capture_count, &opts.capture_names);

    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(&opts.pattern));
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 1;
            pub const NGROUPS: usize = 1;
            // Zero for a literal set: the automaton finds the shortest branch, so
            // there is nothing for the outer length gate to add.
            pub const MIN_LEN: usize = 0;
            // A pure literal alternation has no capture groups, so only the
            // whole-match group ever participates.
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(1);
            pub const PATTERN: &str = #pattern_lit;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] = #capture_names;


            static SET: #rt::OnceLock<#set_ty> = #rt::OnceLock::new();
            #[inline]
            pub fn set() -> &'static #set_ty {
                SET.get_or_init(|| #set_new)
            }

            pub fn run_from(bytes: &[u8], from: usize) -> ::core::option::Option<(usize, usize, Caps)> {
                set().find(bytes, from).map(|(s, e)| (s, e, [::core::option::Option::None; NCAPS]))
            }
        }

        #regex_impl
        #push_type
    }
}

/// Emit a case-sensitive literal matcher whose substring hit is the complete
/// match, so the generated engine does not verify the same bytes a second time.
fn emit_exact_literal(literal: &str, opts: &EmitContext) -> TokenStream {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let rt = &opts.runtime_path;
    let needle_bytes = literal_needle(opts.bytes, literal);
    let needle = Literal::byte_string(&needle_bytes);
    let len = Literal::usize_unsuffixed(needle_bytes.len());
    let regex_impl = emit_regex_impl(
        &type_ident,
        rt,
        &module,
        RegexImplShape::ForwardSpanMemo,
        opts.bytes,
        false,
    );
    let push_type = emit_push_type(&type_ident, vis, rt, opts.bytes, opts.push);
    let pattern_lit = &opts.pattern;
    let capture_names = capture_names_array(opts.capture_count, &opts.capture_names);
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(&opts.pattern));

    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 1;
            pub const NGROUPS: usize = 1;
            pub const MIN_LEN: usize = #len;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(1);
            pub const PATTERN: &str = #pattern_lit;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] = #capture_names;

            static FINDER: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();

            #[inline]
            fn finder() -> &'static #rt::Substring {
                FINDER.get_or_init(|| #rt::Substring::new(#needle))
            }

            #[inline]
            pub fn run_span_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize)> {
                finder().find(bytes, from).map(|start| (start, start + #len))
            }

            #[inline]
            pub fn run_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                run_span_from(bytes, from)
                    .map(|(start, end)| (start, end, [::core::option::Option::None; NCAPS]))
            }

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                finder().count(bytes, #len)
            }
        }

        #regex_impl
        #push_type
    }
}

fn unicode_pair_run(root: &Node) -> Option<(u32, u8)> {
    let Node::Concatenate(nodes) = root else {
        return None;
    };
    let [
        Node::Loop {
            child, min, max, ..
        },
        Node::One(suffix),
    ] = nodes.as_slice()
    else {
        return None;
    };
    if min != max || *min == 0 || !suffix.is_ascii() {
        return None;
    }
    let Node::Concatenate(pair) = child.as_ref() else {
        return None;
    };
    let [Node::Set(letter), Node::Set(number)] = pair.as_slice() else {
        return None;
    };
    let category_mask = |class: &CharClass| {
        if class.negated || !class.ops.is_empty() {
            return None;
        }
        let [
            crate::char_class::ClassItem::Builtin(crate::char_class::Builtin::UnicodeCategory(
                name,
            )),
        ] = class.items.as_slice()
        else {
            return None;
        };
        crate::unicode_categories::category_mask(name)
    };
    (category_mask(letter) == Some(0x1F) && category_mask(number) == Some(0x700))
        .then_some((*min, *suffix as u8))
}

fn unicode_word_runs(root: &Node) -> Option<(u32, u32)> {
    let Node::Concatenate(nodes) = root else {
        return None;
    };
    let [
        Node::Boundary(crate::ast::BoundaryKind::Boundary),
        Node::Loop {
            child,
            min: separators,
            max,
            ..
        },
        Node::SingleLoop {
            unit: final_word,
            min: final_min,
            max: final_max,
            ..
        },
        Node::Boundary(crate::ast::BoundaryKind::Boundary),
    ] = nodes.as_slice()
    else {
        return None;
    };
    if separators != max || *separators == 0 || final_min != final_max || *final_min == 0 {
        return None;
    }
    let Node::Concatenate(group) = child.as_ref() else {
        return None;
    };
    let [
        Node::SingleLoop {
            unit: word,
            min: width,
            max: word_max,
            ..
        },
        Node::Set(non_word),
    ] = group.as_slice()
    else {
        return None;
    };
    let builtin = |class: &CharClass, expected: crate::char_class::Builtin| {
        !class.negated
            && class.ops.is_empty()
            && class.items.as_slice() == [crate::char_class::ClassItem::Builtin(expected)]
    };
    let crate::ast::SingleUnit::Set(word) = word else {
        return None;
    };
    let crate::ast::SingleUnit::Set(final_word) = final_word else {
        return None;
    };
    if width != word_max
        || width != final_min
        || !builtin(word, crate::char_class::Builtin::Word)
        || !builtin(final_word, crate::char_class::Builtin::Word)
        || !builtin(non_word, crate::char_class::Builtin::NotWord)
    {
        return None;
    }
    Some((*width, *separators))
}

fn emit_unicode_word_runs(width: u32, separators: u32, opts: &EmitContext) -> TokenStream {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let rt = &opts.runtime_path;
    let width = Literal::usize_unsuffixed(width as usize);
    let separators = Literal::usize_unsuffixed(separators as usize);
    let regex_impl = emit_regex_impl(
        &type_ident,
        rt,
        &module,
        RegexImplShape::Forward,
        false,
        false,
    );
    let push_type = emit_push_type(&type_ident, vis, rt, false, opts.push);
    let pattern_lit = &opts.pattern;
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(&opts.pattern));
    let gen_attr = generated_code_attr();
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 1;
            pub const NGROUPS: usize = 1;
            pub const MIN_LEN: usize = 0;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(1);
            pub const PATTERN: &str = #pattern_lit;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] =
                &[::core::option::Option::None];

            #[inline]
            pub fn run_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                #rt::find_word_runs(bytes, from, #width, #separators)
                    .map(|(start, end)| {
                        (start, end, [::core::option::Option::None; NCAPS])
                    })
            }
        }

        #regex_impl
        #push_type
    }
}

fn emit_unicode_pair_run(pairs: u32, suffix: u8, opts: &EmitContext) -> TokenStream {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let rt = &opts.runtime_path;
    let pairs = Literal::usize_unsuffixed(pairs as usize);
    let suffix = Literal::u8_suffixed(suffix);
    let regex_impl = emit_regex_impl(
        &type_ident,
        rt,
        &module,
        RegexImplShape::Forward,
        false,
        false,
    );
    let push_type = emit_push_type(&type_ident, vis, rt, false, opts.push);
    let pattern_lit = &opts.pattern;
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(&opts.pattern));
    let gen_attr = generated_code_attr();
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 1;
            pub const NGROUPS: usize = 1;
            pub const MIN_LEN: usize = 0;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(1);
            pub const PATTERN: &str = #pattern_lit;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] =
                &[::core::option::Option::None];

            #[inline]
            pub fn run_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                #rt::find_letter_number_pairs(bytes, from, #pairs, #suffix)
                    .map(|(start, end)| {
                        (start, end, [::core::option::Option::None; NCAPS])
                    })
            }
        }

        #regex_impl
        #push_type
    }
}

fn emit_shift_and(
    plan: &shift_and::ShiftAndPlan,
    opts: &EmitContext,
    line_anchored: bool,
) -> TokenStream {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let rt = &opts.runtime_path;
    let entries = plan.table.iter().map(|mask| Literal::u64_suffixed(*mask));
    let init = Literal::u64_suffixed(plan.init);
    let end_bit = plan.patterns[0].end_bit;
    let end = Literal::u64_suffixed(1u64 << end_bit);
    let width = Literal::usize_unsuffixed(end_bit as usize + 1);
    let terminator = Literal::u8_unsuffixed(opts.line_terminator);
    let find = if line_anchored {
        quote! {
            #rt::shift_and_find_line(
                bytes, from, &B, #init, #end, #width, #terminator
            )
        }
    } else {
        quote! { #rt::shift_and_find(bytes, from, &B, #init, #end, #width) }
    };
    let count = if line_anchored {
        quote! {
            #rt::shift_and_count_lines(bytes, &B, #init, #end, #width, #terminator)
        }
    } else {
        quote! { #rt::shift_and_count(bytes, &B, #init, #end) }
    };
    let regex_impl = emit_regex_impl(
        &type_ident,
        rt,
        &module,
        RegexImplShape::ForwardMemo,
        false,
        false,
    );
    let push_type = emit_push_type(&type_ident, vis, rt, false, opts.push);
    let pattern_lit = &opts.pattern;
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(&opts.pattern));
    let gen_attr = generated_code_attr();
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 1;
            pub const NGROUPS: usize = 1;
            pub const MIN_LEN: usize = #width;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(1);
            pub const PATTERN: &str = #pattern_lit;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] =
                &[::core::option::Option::None];
            const B: [u64; 256] = [ #( #entries ),* ];

            #[inline]
            pub fn run_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                #find
                    .map(|(start, end)| {
                        (start, end, [::core::option::Option::None; NCAPS])
                    })
            }

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #count
            }
        }

        #regex_impl
        #push_type
    }
}

fn line_shift_and(root: &Node, terminator: u8) -> Option<shift_and::ShiftAndPlan> {
    let plan = shift_and::plan_line(root, terminator)?;
    plan.wide.is_empty().then_some(plan)
}

/// How many alternatives the backtracker would try at one position.
///
/// The tier's whole claim is that reading each byte once beats attempting the
/// pattern once per position, and the size of that win is the number of
/// attempts a position costs. An alternation is where that number comes from:
/// the branches are tried in order, so a 990-branch alternation is 990 attempts
/// where a two-branch one is two.
///
/// Branches are summed across nesting rather than maxed, because an alternation
/// inside an alternation multiplies the attempts rather than replacing them,
/// and a sum is the cheap under-estimate of a product that never over-claims.
fn alternation_width(node: &Node) -> usize {
    match node {
        Node::Alternate(v) => v.len() + v.iter().map(alternation_width).sum::<usize>(),
        Node::Concatenate(v) => v.iter().map(alternation_width).sum(),
        Node::Loop { child, .. }
        | Node::Capture { child, .. }
        | Node::Atomic(child)
        | Node::Lookaround { child, .. } => alternation_width(child),
        _ => 0,
    }
}

fn trailing_literal(root: &Node) -> Option<String> {
    match root {
        Node::One(c) => return Some(c.to_string()),
        Node::Multi(s) => return Some(s.clone()),
        Node::Atomic(child) | Node::Capture { child, .. } => return trailing_literal(child),
        _ => {}
    }
    let Node::Concatenate(nodes) = root else {
        return None;
    };
    let mut literal = String::new();
    for node in nodes.iter().rev() {
        match node {
            Node::Anchor(_) | Node::Boundary(_) | Node::Empty => continue,
            Node::One(c) => literal.insert(0, *c),
            Node::Multi(s) => literal.insert_str(0, s),
            Node::Atomic(child) | Node::Capture { child, .. } => {
                let nested = trailing_literal(child)?;
                literal.insert_str(0, &nested);
            }
            _ => break,
        }
    }
    (!literal.is_empty()).then_some(literal)
}

fn erase_captures(node: &Node) -> Node {
    match node {
        Node::Capture { child, .. } => erase_captures(child),
        Node::Concatenate(children) => {
            Node::Concatenate(children.iter().map(erase_captures).collect())
        }
        Node::Alternate(branches) => Node::Alternate(branches.iter().map(erase_captures).collect()),
        Node::Loop {
            child,
            min,
            max,
            kind,
        } => Node::Loop {
            child: Box::new(erase_captures(child)),
            min: *min,
            max: *max,
            kind: *kind,
        },
        Node::Atomic(child) => Node::Atomic(Box::new(erase_captures(child))),
        Node::Lookaround {
            negative,
            behind,
            child,
        } => Node::Lookaround {
            negative: *negative,
            behind: *behind,
            child: Box::new(erase_captures(child)),
        },
        Node::ExpressionConditional { cond, yes, no } => Node::ExpressionConditional {
            cond: Box::new(erase_captures(cond)),
            yes: Box::new(erase_captures(yes)),
            no: Box::new(erase_captures(no)),
        },
        _ => node.clone(),
    }
}

fn flatten_erased(node: Node) -> Node {
    match node {
        Node::Concatenate(children) => {
            let mut flattened = Vec::with_capacity(children.len());
            for child in children {
                match flatten_erased(child) {
                    Node::Concatenate(nested) => flattened.extend(nested),
                    child => flattened.push(child),
                }
            }
            Node::Concatenate(flattened)
        }
        Node::Alternate(branches) => {
            let mut flattened = Vec::with_capacity(branches.len());
            for branch in branches {
                match flatten_erased(branch) {
                    Node::Alternate(nested) => flattened.extend(nested),
                    branch => flattened.push(branch),
                }
            }
            Node::Alternate(flattened)
        }
        Node::Loop {
            child,
            min,
            max,
            kind,
        } => Node::Loop {
            child: Box::new(flatten_erased(*child)),
            min,
            max,
            kind,
        },
        Node::Atomic(child) => Node::Atomic(Box::new(flatten_erased(*child))),
        node => node,
    }
}

/// The narrowest alternation worth a table.
///
/// Measured, not reasoned: with the tier selected on "no literal to scan for"
/// alone, `benches/icount` moved 36 cases the wrong way -- `class/dense` by 39x
/// -- because a byte-set start is not the absence of a prefilter but a *SIMD*
/// one, and one table lookup per byte is far more work than one vector compare
/// per sixteen. The tier only recovers that when the alternative is to try the
/// pattern many times over at every one of those bytes.
///
/// Sixteen is where the emitted first-byte dispatch stops being the cheaper
/// answer to a wide alternation; below it the backtracker jumps straight to the
/// branches that can match and the table has nothing to win back.
const MIN_ALTERNATION_FOR_DFA: usize = 16;

/// Is a table walk better than what the emitter would otherwise produce?
///
/// The DFA reads every byte, and so does nothing else. Every alternative the
/// emitter has -- a `memmem` scan for a literal, a Teddy scan for a set of them,
/// a vectorized byte-set scan for a first set -- reads a fraction of the bytes
/// and skips the rest, and no per-byte table lookup competes with that on the
/// bytes they skip. So the tier is *not* the best strategy wherever it applies;
/// it is the best strategy where the per-position work it replaces is large
/// enough to pay for reading every byte.
///
/// Two conditions, and both were established by measurement rather than by
/// argument. There must be no start optimisation at all -- see
/// [`MIN_ALTERNATION_FOR_DFA`] for what happened when `FirstSet` was admitted --
/// and the pattern must be a wide alternation, which is the only shape whose
/// per-position cost grows without bound.
///
/// The two backward-walking prefilters are asked about before
/// `compute_start_opt` is consulted at all, because that is the order
/// `emit_next_start` itself works in: a pattern it answers with a reverse inner
/// literal or a trailing class pair never reaches the start analysis, so reading
/// only `compute_start_opt` sees `None` for a pattern that was going to be
/// searched by `memmem` and takes it.
///
/// This is a threshold, and thresholds are wrong until measured. It is reported
/// in `CodegenFacts` so a test can pin it, and it is the first thing to revisit
/// when a rebar case moves the wrong way.
pub(crate) fn dfa_beats_the_alternative(root: &Node, bytes: bool) -> bool {
    if pure_literal(root).is_some() {
        return false;
    }
    if has_bounded_partition_ambiguity(root) || has_unbounded_lazy_loop_with_continuation(root) {
        return true;
    }
    if detect_reverse_inner(root).is_some() || detect_trailing_classpair(root).is_some() {
        return false;
    }
    if has_long_bounded_run_with_continuation(root) {
        return true;
    }
    if alternation_width(root) < MIN_ALTERNATION_FOR_DFA {
        return false;
    }
    matches!(
        compute_start_opt(root, bytes),
        StartOpt::FirstSet(_) | StartOpt::None
    )
}

/// Emit a complete, self-contained matcher for `root` (already parsed & reduced).
pub(crate) fn emit_regex(root: &Node, opts: &EmitContext) -> TokenStream {
    emit_regex_reporting(root, opts).0
}

/// Leading assertions that can be re-emitted in front of a byte-run's fused
/// loop without changing the position the loop receives.
fn leading_assertions_for_run(
    root: &Node,
    run: Option<(*const CharClass, u32)>,
) -> Option<&[Node]> {
    let (cc_ptr, run_min) = run?;
    let Node::Concatenate(children) = root else {
        return None;
    };
    let run_index = children
        .iter()
        .position(|node| !matches!(node, Node::Anchor(_) | Node::Boundary(_)))?;
    match &children[run_index] {
        Node::SingleLoop {
            unit: SingleUnit::Set(cc),
            min,
            ..
        } if std::ptr::eq(cc_ptr, cc) && run_min == *min => Some(&children[..run_index]),
        _ => None,
    }
}

fn lazy_any_suffix(root: &Node) -> Option<(Node, u32)> {
    let Node::Concatenate(children) = root else {
        return None;
    };
    let Some(Node::SingleLoop {
        unit: SingleUnit::Set(cc),
        min: 0,
        max,
        kind: LoopKind::Lazy,
    }) = children.first()
    else {
        return None;
    };
    if children.len() < 2 || !class_is_any(cc) {
        return None;
    }
    Some((Node::concat(children[1..].to_vec()), *max))
}

fn emit_lazy_any_suffix(suffix: &Node, max: u32, opts: &EmitContext) -> TokenStream {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let suffix_type = format!("{}LazySuffix", opts.type_name);
    let suffix_module = Ident::new(
        &format!("__regexity_{}", suffix_type.to_lowercase()),
        Span::call_site(),
    );
    let suffix_opts = EmitContext {
        type_name: suffix_type,
        pattern: opts.pattern.clone(),
        visibility: TokenStream::new(),
        attributes: generated_code_attr(),
        runtime_path: opts.runtime_path.clone(),
        capture_count: 0,
        capture_names: HashMap::new(),
        right_to_left: false,
        line_terminator: opts.line_terminator,
        unset_backref: opts.unset_backref,
        bytes: opts.bytes,
        heuristics: opts.heuristics,
        push: None,
        dfa: None,
    };
    let suffix_tokens = emit_regex(suffix, &suffix_opts);
    let rt = &opts.runtime_path;
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let pattern_lit = &opts.pattern;
    let regex_impl = emit_regex_impl(
        &type_ident,
        rt,
        &module,
        RegexImplShape::Forward,
        opts.bytes,
        false,
    );
    let push_type = emit_push_type(&type_ident, vis, rt, opts.bytes, opts.push);
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(&opts.pattern));
    let gen_attr = generated_code_attr();
    let recover_start = if max == INFINITE {
        quote! { let start = from; }
    } else {
        let max = Literal::u32_unsuffixed(max);
        quote! {
            let mut start = suffix_start;
            for _ in 0..#max {
                if start <= from {
                    start = from;
                    break;
                }
                let previous = #rt::prev_pos(bytes, start, true);
                if previous < from {
                    start = from;
                    break;
                }
                start = previous;
            }
        }
    };
    quote! {
        #suffix_tokens

        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 1;
            pub const NGROUPS: usize = 1;
            pub const MIN_LEN: usize = 0;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(1);
            pub const PATTERN: &str = #pattern_lit;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] =
                &[::core::option::Option::None];

            #[inline]
            pub fn run_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                super::#suffix_module::run_from(bytes, from).map(|(suffix_start, end, _)| {
                    #recover_start
                    (start, end, [::core::option::Option::None; NCAPS])
                })
            }
        }

        #regex_impl
        #push_type
    }
}

/// [`emit_regex`], also reporting which codegen decisions were taken.
///
/// The facts come from the sites that make the choices rather than from a second
/// reading of the same predicates, so they cannot drift from the emitted code --
/// which is the whole point of having them. See [`CodegenFacts`].
pub(crate) fn emit_regex_reporting(root: &Node, opts: &EmitContext) -> (TokenStream, CodegenFacts) {
    if opts.heuristics
        && !opts.right_to_left
        && opts.capture_count == 0
        && let Some((suffix, max)) = lazy_any_suffix(root)
    {
        return (
            emit_lazy_any_suffix(&suffix, max, opts),
            CodegenFacts {
                strategy: SearchStrategy::LazyAnySuffix,
                memoized: false,
                fused_leading_run: false,
                emitted_funcs: 0,
                alternation_switches: 0,
            },
        );
    }
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.line_terminator == b'\n'
        && opts.capture_count == 0
        && let Some((width, separators)) = unicode_word_runs(root)
    {
        return (
            emit_unicode_word_runs(width, separators, opts),
            CodegenFacts {
                strategy: SearchStrategy::UnicodeWordRuns,
                memoized: false,
                fused_leading_run: false,
                emitted_funcs: 0,
                alternation_switches: 0,
            },
        );
    }
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.capture_count == 0
        && let Some((pairs, suffix)) = unicode_pair_run(root)
    {
        return (
            emit_unicode_pair_run(pairs, suffix, opts),
            CodegenFacts {
                strategy: SearchStrategy::UnicodePairRun,
                memoized: false,
                fused_leading_run: false,
                emitted_funcs: 0,
                alternation_switches: 0,
            },
        );
    }
    // Pure-literal alternations of two or more literals use direct literal search
    // instead of the CPS engine; single literals use substring scanners.
    if opts.heuristics
        && !opts.right_to_left
        && opts.capture_count == 0
        && let Some((literals, false)) = as_pure_literal_set(root)
        && let [literal] = literals.as_slice()
        && !literal.is_empty()
        && literal_needle(opts.bytes, literal).len() <= 256
        && literal_prefilter_ok(opts.bytes, literal)
    {
        return (
            emit_exact_literal(literal, opts),
            CodegenFacts {
                strategy: SearchStrategy::Literal,
                memoized: false,
                fused_leading_run: false,
                emitted_funcs: 0,
                alternation_switches: 0,
            },
        );
    }
    if opts.heuristics
        && !opts.right_to_left
        && opts.capture_count == 0
        && let Some((literals, ci)) = as_pure_literal_set(root)
        && literals.len() >= 2
        && literals.iter().all(|l| literal_prefilter_ok(opts.bytes, l))
    {
        return (
            emit_literal_set(&literals, ci, opts),
            CodegenFacts {
                strategy: SearchStrategy::LiteralSet,
                memoized: false,
                fused_leading_run: false,
                emitted_funcs: 0,
                alternation_switches: 0,
            },
        );
    }
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.capture_count == 0
        && let Some(plan) = line_shift_and(root, opts.line_terminator)
        && plan.patterns[0].end_bit >= 15
    {
        return (
            emit_shift_and(&plan, opts, true),
            CodegenFacts {
                strategy: SearchStrategy::ShiftAnd,
                memoized: false,
                fused_leading_run: false,
                emitted_funcs: 0,
                alternation_switches: 0,
            },
        );
    }
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.capture_count == 0
        && let Some(plan) = shift_and::plan_single(root)
        && plan.wide.is_empty()
        && plan.patterns[0].end_bit >= 15
    {
        return (
            emit_shift_and(&plan, opts, false),
            CodegenFacts {
                strategy: SearchStrategy::ShiftAnd,
                memoized: false,
                fused_leading_run: false,
                emitted_funcs: 0,
                alternation_switches: 0,
            },
        );
    }
    if opts.capture_count == 0
        && let Some(dfa) = &opts.dfa
        && !dfa.quit_non_ascii
        && dfa_beats_the_alternative(root, opts.bytes)
    {
        let required_byte = trailing_literal(root).and_then(|literal| {
            literal_needle(opts.bytes, &literal)
                .into_iter()
                .min_by_key(|&byte| byte_freq(byte))
        });
        return (
            emit_dfa(dfa, opts, required_byte),
            CodegenFacts {
                strategy: SearchStrategy::Dfa,
                memoized: false,
                fused_leading_run: false,
                emitted_funcs: 0,
                alternation_switches: 0,
            },
        );
    }
    // A DFA has forgotten which path supplied a capture, but it has not
    // forgotten the whole-match span. For captured patterns it finds that span
    // first, then the ordinary emitted matcher runs once at the exact start to
    // recover groups. If the two ever disagree about the end, `run_from` falls
    // back to the ordinary search rather than returning a wrong answer.
    let hybrid_dfa = opts
        .dfa
        .as_deref()
        .filter(|_| dfa_beats_the_alternative(root, opts.bytes));
    // Emitting the pattern twice is not free: at nine groups it grew the
    // Apache-log codegen case by 67%. Sixteen keeps ordinary structured
    // patterns on one matcher while covering the 89- and 97-slot rebar cases
    // where copying capture state consumed a material part of the runtime.
    let literal_span_matcher = opts.capture_count > 0 && {
        let erased = erase_captures(root);
        as_pure_literal_set(&erased).is_some_and(|(literals, _)| {
            literals.len() >= 2
                && literals
                    .iter()
                    .all(|literal| literal_prefilter_ok(opts.bytes, literal))
        })
    };
    let shared_span_count = matches!(root, Node::Alternate(branches) if branches.len() >= 64);
    let span_matcher = if hybrid_dfa.is_none()
        && !opts.right_to_left
        && ((opts.capture_count >= 16 && root.memo_safe()) || literal_span_matcher)
    {
        let span_type = format!("{}SpanOnly", opts.type_name);
        let span_module = Ident::new(
            &format!("__regexity_{}", span_type.to_lowercase()),
            Span::call_site(),
        );
        let span_opts = EmitContext {
            type_name: span_type,
            pattern: opts.pattern.clone(),
            visibility: TokenStream::new(),
            attributes: generated_code_attr(),
            runtime_path: opts.runtime_path.clone(),
            capture_count: 0,
            capture_names: HashMap::new(),
            right_to_left: false,
            line_terminator: opts.line_terminator,
            unset_backref: opts.unset_backref,
            bytes: opts.bytes,
            heuristics: opts.heuristics,
            push: None,
            dfa: None,
        };
        let erased = erase_captures(root);
        let erased = if shared_span_count {
            flatten_erased(erased)
        } else {
            erased
        };
        let span_tokens = emit_regex(&erased, &span_opts);
        let span_attr = generated_code_attr();
        let span_count = shared_span_count.then(|| {
            quote! {
                #[inline]
                pub(super) fn count(bytes: &[u8]) -> usize {
                    #span_module::count(bytes)
                }
            }
        });
        Some((
            quote! {
                #span_attr
                mod #span_module {
                    #span_tokens

                    #[inline]
                    pub(super) fn run_from(
                        bytes: &[u8],
                        from: usize,
                    ) -> ::core::option::Option<(usize, usize)> {
                        #span_module::run_from(bytes, from)
                            .map(|(start, end, _)| (start, end))
                    }

                    #span_count
                }
            },
            span_module,
        ))
    } else {
        None
    };
    let dir = if opts.right_to_left {
        Dir::Backward
    } else {
        Dir::Forward
    };
    let rt0 = &opts.runtime_path;
    // Emission is what decides whether any memo point is actually wanted: an
    // alternation that compiles to a first-byte switch needs none. So try with
    // memoization available, and if nothing asked for it, emit again without it
    // rather than carry a `Ctx` no one reads.
    //
    // The count threshold measures a *static* chain of ambiguity points, whose
    // cost is 2^k. Two shapes are not that shape, and each bypasses the count.
    //
    // An ambiguous general loop is one point repeated once per iteration, so its
    // chain is as long as the input and a single one is already fatal.
    //
    // Ambiguous *unbounded single* loops are the polynomial cousin: each offers
    // O(n) split points rather than a constant number, so k of them cost O(n^k),
    // which the 2^k argument does not bound at all. Two is the line, because one
    // costs O(n) per start and an unanchored search already walks every start.
    // See `unbounded_ambiguity_exponent` for the full reasoning.
    let mut memo_nodes = HashSet::new();
    collect_memo_points(root, &mut memo_nodes);
    // A backreference used to veto memoization for the whole pattern, on the
    // grounds that the table is keyed on position alone and a backreference
    // reads a capture slot. That is true of a point a live slot reaches, and of
    // no other: `(?:([ab]+)\1)+c` writes group 1 in the body before reading it,
    // so at the loop's re-entry the slot is dead and the position is once again
    // the whole state. Nothing here changes for a pattern with no backreference
    // -- the set stays empty and every candidate is allowed, as before.
    let mut memo_unsound = HashSet::new();
    if !root.memo_safe() {
        collect_memo_unsound(root, &HashSet::new(), &mut memo_unsound);
    }
    let unbounded_point =
        has_ambiguous_general_loop(root) || unbounded_ambiguity_exponent(root) >= 2;
    // The leading class run `next_start` will confirm, if it will confirm one.
    // `run_forward` calls the entry point only on a position `next_start` just
    // returned, so on that one call site the loop's first `min` characters are
    // already known to match -- but only when every member is ASCII, since it is
    // confirmed bytes that have to stand for confirmed characters.
    //
    // The confirmation has to come from the strategy that is actually emitted,
    // not from the one `compute_start_opt` would pick. `emit_next_start` tries
    // the reverse inner-literal and trailing class-pair paths *first*, and
    // neither of them confirms a leading run: both can yield `start` itself as a
    // fallback when the backward walk lands before it. Fusing against one of
    // those produces an entry point that skips the run's first `min` characters
    // on a position where the run does not occur at all, which is a wrong answer
    // rather than a slow one. `fused_leading_run_implies_a_confirming_strategy`
    // pins the agreement, so this list cannot fall out of step with the order
    // over there without a test failing.
    //
    // `leading_class_run` is asked first even though it is `compute_start_opt`
    // that decides: it is a walk down the left spine where the other is the
    // whole start analysis, and a pattern without a leading run -- most of them
    // -- should not pay for a second opinion on a question already settled.
    let (fuse_run, fuse_run_end) = if opts.right_to_left || !opts.heuristics {
        (None, false)
    } else {
        let run = leading_class_run(root)
            .map(|(cc, min, _)| (cc, min))
            .filter(|_| {
                detect_reverse_inner(root).is_none() && detect_trailing_classpair(root).is_none()
            });
        match (run, compute_start_opt(root, opts.bytes)) {
            (
                Some((cc, min)),
                StartOpt::ClassRun {
                    include_high: false,
                    ..
                },
            ) => (Some((std::ptr::from_ref(cc), min)), false),
            (Some((cc, min)), StartOpt::CharClassRun { .. }) => {
                (Some((std::ptr::from_ref(cc), min)), true)
            }
            _ => (None, false),
        }
    };
    // The `bool` is whether `next_start` is a scanner *factory* (something was
    // hoisted out of the candidate loop) rather than the scanner itself.
    let emit_all = |memo: bool| -> (
        Emitter,
        Ident,
        TokenStream,
        bool,
        Option<Ident>,
        SearchStrategy,
    ) {
        let mut em = Emitter::new(
            opts.runtime_path.clone(),
            dir,
            opts.capture_count as usize + 1,
        );
        em.line_terminator = opts.line_terminator;
        em.unset_backref = opts.unset_backref;
        em.bytes = opts.bytes;
        em.memo = memo;
        em.fuse_run = fuse_run;
        if memo {
            em.memo_nodes.clone_from(&memo_nodes);
            em.memo_unsound.clone_from(&memo_unsound);
        }
        let accept = em.accept_ident();
        em.fuse_run_end = fuse_run_end;
        let entry = em.emit(root, &accept);
        // Fusion applies only if the fused loop *is* the whole entry point; a
        // leading run nested under some other state is entered from positions
        // `next_start` never vouched for.
        let fused_entry = match em.fused.clone() {
            Some((plain, fused, _)) if plain == entry => Some(fused),
            Some((_, fused, idx)) if !em.fuse_run_end => {
                if let Some(prefix) = leading_assertions_for_run(root, em.fuse_run) {
                    Some(em.emit_concat(prefix, &fused))
                } else {
                    em.funcs.remove(idx);
                    None
                }
            }
            // Unreachable, so it is not emitted at all: a dead function is
            // generated source every user of the pattern compiles.
            Some((_, _, idx)) => {
                em.funcs.remove(idx);
                None
            }
            None => None,
        };
        if fused_entry.is_none() {
            em.fuse_run_end = false;
        }
        let mut hoisted = false;
        // Right-to-left emits no `next_start` at all, so no start strategy is
        // chosen for it -- reported as `None` rather than invented.
        let mut strategy = SearchStrategy::None;
        let next_start_def = if opts.right_to_left {
            quote! {}
        } else {
            let scan = emit_next_start(&mut em, root, rt0, opts.heuristics);
            strategy = scan.strategy;
            let (next_defs, next_prep, next_body) = (scan.defs, scan.prep, scan.body);
            hoisted = !next_prep.is_empty();
            let next_start_result = if em.fuse_run_end && fused_entry.is_some() {
                quote! { ::core::option::Option<(usize, usize)> }
            } else {
                quote! { ::core::option::Option<usize> }
            };
            // With something to hoist, `next_start` *returns* the scanner rather
            // than being it: `next_prep` resolves the `OnceLock`-held prefilter
            // outside the closure, so the atomic probe is paid once per search
            // instead of once per candidate -- `run_forward` calls the scanner at
            // every candidate.
            //
            // With nothing to hoist, the plain function is emitted instead. The
            // wrapper is not free at build time: it costs about 35,000 retired
            // instructions per pattern in `codegen_icount`, which is 4.8% of the
            // smallest case. Patterns that would gain nothing from it should not
            // pay that, and this is also why nothing here carries a doc comment
            // -- a six-line one cost ~400 bytes of generated source per pattern
            // and tripped the codegen-size gate.
            if next_prep.is_empty() {
                quote! {
                    #next_defs
                    #[inline]
                    fn next_start(bytes: &[u8], start: usize) -> #next_start_result {
                        #next_body
                    }
                }
            } else {
                quote! {
                    #next_defs
                    #[inline]
                    fn next_start() -> impl ::core::ops::Fn(&[u8], usize) -> #next_start_result
                    {
                        #next_prep
                        move |bytes: &[u8], start: usize| { #next_body }
                    }
                }
            }
        };
        (em, entry, next_start_def, hoisted, fused_entry, strategy)
    };
    let (em, entry, next_start_def, hoisted, fused_entry, strategy) = {
        let wanted = unbounded_point || memo_nodes.len() >= MEMO_THRESHOLD;
        let first = emit_all(wanted);
        // No point placed at all means emission found every candidate unsound --
        // typically under a nullable general loop -- and no bypass can change
        // that, so the second pass is always worth it. Otherwise only the count
        // path retries: the bypasses want memoization on whatever the count says.
        let useless =
            first.0.memo_points == 0 || (!unbounded_point && first.0.memo_points < MEMO_THRESHOLD);
        if first.0.memo && useless {
            emit_all(false)
        } else {
            first
        }
    };

    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let rt = &opts.runtime_path;
    let ngroups = Literal::usize_unsuffixed(opts.capture_count as usize + 1);
    // `+ 1` for the whole-match group, which always participates.
    let static_ngroups = if let Some(n) = root.static_capture_count() {
        let n = Literal::usize_unsuffixed(n as usize + 1);
        quote! { ::core::option::Option::Some(#n) }
    } else {
        quote! { ::core::option::Option::None }
    };

    let mut names: Vec<(&String, &u32)> = opts.capture_names.iter().collect();
    names.sort_by_key(|(_, n)| **n);

    // Resolving a name is a compile-time problem, so solve it at compile time: a
    // `match` over the literal names is lowered by rustc to a switch on length and
    // a `memcmp` per surviving candidate. It replaces a `&[(&str, usize)]` static
    // that `Captures` carried by reference and walked linearly; that static is gone,
    // so the names now reach the surface only through `CAPTURE_NAMES`.
    let name_arms = names.iter().map(|(name, num)| {
        let s = name.as_str();
        let n = Literal::usize_unsuffixed(**num as usize);
        quote! { #s => ::core::option::Option::Some(#n), }
    });
    // A pattern with no named groups emits nothing at all and inherits the
    // runtime's resolver through `impl_regex!`: the majority of matchers have no
    // names, and making every one of them carry a stub that always misses cost
    // 180 bytes of generated source apiece for no benefit.
    let name_index_fn = if names.is_empty() {
        TokenStream::new()
    } else {
        quote! {
            /// Resolve a capture-group name to its group index.
            #[inline]
            pub fn name_index(name: &str) -> ::core::option::Option<usize> {
                match name {
                    #( #name_arms )*
                    _ => ::core::option::Option::None,
                }
            }
        }
    };

    // Read these AFTER next_start may have emitted extra functions/slots.
    let total_slots = em.next_slot;
    let funcs = &em.funcs;
    let ncaps = Literal::usize_unsuffixed(total_slots);

    // Empty-match stepping advances by one character in text mode and by one byte
    // in byte mode, so the iteration helpers need to know which.
    let utf8_lit = !opts.bytes;
    // A match needs at least `min_length` characters of haystack left, and every
    // character is at least one byte, so a shorter remainder can be rejected in one
    // comparison rather than by scanning and failing. This is what makes a fully
    // anchored fixed-width pattern reject a wrong-length haystack in constant time.
    // Lookbehind is unaffected: the characters it needs sit *before* the search
    // position, which this never counts.
    //
    // Restricted to start-anchored forward patterns, and that restriction is load
    // bearing rather than conservative. An anchored `run_from` makes at most one
    // match attempt, so the gate can only remove work. An *unanchored* `run_from` is
    // the body of the counting and iteration loops, and growing it there costs more
    // than the gate saves: measured on the feature suite, gating unanchored patterns
    // too bought 20.3x on `length/unanchored-too-long` but paid 5.3% on
    // `loop/general` and 1-1.4% on four other scanning cases, for a check that on a
    // 64 KB haystack never fires. Revisit only with a benchmark that shows an
    // unanchored pattern being run against many short records.
    let min_len = crate::reduce::min_length(root);
    // Exported so the outer drivers can gate once per *search*. The `run_from`
    // gate below stays restricted to anchored patterns for the reason recorded
    // there; this constant is what lets an unanchored pattern be rejected too,
    // from `find_at`/`captures_at`/`captures_read_at`/`count`, where the check is
    // loop-invariant and cannot touch the scanning loop.
    //
    // Right-to-left is excluded: `run_from(bytes, end)` searches the prefix
    // ending at `end`, so a haystack-length comparison against `start` does not
    // describe what remains to be searched.
    let min_len_const = if opts.right_to_left {
        Literal::usize_unsuffixed(0)
    } else {
        Literal::usize_unsuffixed(min_len as usize)
    };
    let length_gate = if min_len == 0 || opts.right_to_left || !anchored_to_start(root) {
        quote! {}
    } else {
        let min_len = Literal::usize_unsuffixed(min_len as usize);
        quote! {
            // `find_at` permits a start past the end of the haystack, so this
            // subtraction has to saturate rather than wrap.
            if bytes.len().saturating_sub(from) < #min_len {
                return ::core::option::Option::None;
            }
        }
    };
    // Capture searches over short records otherwise construct the full generated
    // search state before the reverse-inner scanner can reject the record. A
    // required rare byte rejects sparse misses first; successful records merely
    // repeat one cheap probe. This cut rebar's line-oriented Ruff `noqa` case
    // from 368.7M to 180.7M retired instructions.
    let reverse_inner_guard =
        (opts.heuristics && opts.capture_count > 0 && !anchored_to_start(root))
            .then(|| detect_reverse_inner(root).map(|(_, literal, _)| literal))
            .flatten();
    let guarded_literal = reverse_inner_guard.or_else(|| {
        opts.heuristics
            .then(|| trailing_literal(root))
            .flatten()
            .filter(|literal| !literal.is_empty())
            .filter(|_| {
                matches!(
                    strategy,
                    SearchStrategy::FirstSet
                        | SearchStrategy::Literal
                        | SearchStrategy::Literals
                        | SearchStrategy::ClassRun
                        | SearchStrategy::CharClassRun
                        | SearchStrategy::Dfa
                        | SearchStrategy::None
                        | SearchStrategy::LineStart
                )
            })
            .filter(|_| detect_reverse_inner(root).is_none())
    });
    let required_byte = guarded_literal
        .map(|literal| literal_needle(opts.bytes, &literal))
        .and_then(|needle| needle.into_iter().min_by_key(|&byte| byte_freq(byte)))
        .or_else(|| {
            (opts.heuristics && opts.capture_count > 0 && strategy == SearchStrategy::None)
                .then(|| {
                    required_ascii_bytes(root)
                        .into_iter()
                        .min_by_key(|&byte| byte_freq(byte))
                })
                .flatten()
        });
    let required_guard = if let Some(required_byte) = required_byte {
        let required_byte = Literal::u8_suffixed(required_byte);
        quote! {
            if !#rt::contains_byte(bytes, from, #required_byte) {
                return ::core::option::Option::None;
            }
        }
    } else {
        quote! {}
    };
    let count_required_byte = opts
        .heuristics
        .then(|| trailing_literal(root))
        .flatten()
        .filter(|literal| !literal.is_empty())
        .map(|literal| literal_needle(opts.bytes, &literal))
        .and_then(|needle| needle.into_iter().min_by_key(|&byte| byte_freq(byte)));
    let required_count_guard = count_required_byte.map_or_else(TokenStream::new, |byte| {
        let byte = Literal::u8_suffixed(byte);
        quote! {
            if !#rt::contains_byte(bytes, 0, #byte) {
                return 0;
            }
        }
    });

    // Forward iteration helper for forward patterns; for RTL, `run_from(bytes, end)`
    // returns the rightmost match whose end is `<= end`.
    // The memo outlives the start-position loop on purpose. A memoized function's
    // answer depends only on its position, so a suffix that failed stays failed no
    // matter which start position led there; sharing one table across every
    // attempt is what keeps an unanchored search over an ambiguous pattern from
    // redoing the whole search at each start.
    let nmemo = Literal::usize_unsuffixed(em.memo_points);
    let memo_decl = if em.memo {
        quote! { let mut memo = #rt::Memo::new(#nmemo, bytes.len()); }
    } else {
        quote! {}
    };
    let entry_arg = if em.memo {
        quote! { |b, c, s| entry(b, c, &mut memo, s) }
    } else {
        quote! { entry }
    };
    // `run_forward` -- and only `run_forward` -- attempts a match exactly where
    // `next_start` said to, so it is the one caller that may enter the leading
    // loop past the characters the run scan already confirmed. The public
    // `entry` stays unfused for every other caller, which chooses its own
    // positions.
    let forward_entry_arg = match &fused_entry {
        Some(fused) if em.memo => quote! {
            |b, c, s| { let mut ctx = Ctx { caps: c, memo: &mut memo }; #fused(b, &mut ctx, s) }
        },
        Some(fused) => quote! { #fused },
        None => entry_arg.clone(),
    };
    let ctx_def = em.ctx_def(rt);
    let (memo_param, entry_body) = if em.memo {
        (
            quote! { memo: &mut #rt::Memo, },
            quote! {
                let mut ctx = Ctx { caps, memo };
                #entry(bytes, &mut ctx, start)
            },
        )
    } else {
        (quote! {}, quote! { #entry(bytes, caps, start) })
    };
    let next_start_arg = if hoisted {
        quote! { next_start() }
    } else {
        quote! { next_start }
    };
    let run_forward = if em.fuse_run_end && fused_entry.is_some() {
        quote! { #rt::run_forward_confirmed }
    } else {
        quote! { #rt::run_forward }
    };
    let dfa_tables_def = hybrid_dfa
        .map(|dfa| emit_dfa_tables(dfa, rt))
        .unwrap_or_default();
    let hybrid_quits = hybrid_dfa.is_some_and(|dfa| dfa.quit_non_ascii);
    let run_from = if opts.right_to_left {
        quote! {
            #[inline]
            pub fn run_from(bytes: &[u8], end: usize) -> ::core::option::Option<(usize, usize, Caps)> {
                #memo_decl
                #rt::run_backward_from::<NCAPS, _>(bytes, #utf8_lit, end, #entry_arg)
            }
        }
    } else if hybrid_quits {
        quote! {
            #[inline]
            pub fn run_span_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize)> {
                match #rt::dfa_try_find_span(
                    &f_tables(),
                    &r_tables(),
                    bytes,
                    from,
                    TERMINATOR,
                ) {
                    #rt::DfaSpanOutcome::Found(start, end) => {
                        ::core::option::Option::Some((start, end))
                    }
                    #rt::DfaSpanOutcome::NoMatch => ::core::option::Option::None,
                    #rt::DfaSpanOutcome::Quit => {
                        run_from(bytes, from).map(|(start, end, _)| (start, end))
                    }
                }
            }

            #[inline]
            pub fn run_from(bytes: &[u8], from: usize) -> ::core::option::Option<(usize, usize, Caps)> {
                #length_gate
                #required_guard
                #memo_decl
                #run_forward::<NCAPS, _, _>(
                    bytes,
                    #utf8_lit,
                    from,
                    #next_start_arg,
                    #forward_entry_arg,
                )
            }
        }
    } else if hybrid_dfa.is_some() {
        quote! {
            #[inline]
            pub fn run_span_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize)> {
                match #rt::dfa_try_find_span(
                    &f_tables(),
                    &r_tables(),
                    bytes,
                    from,
                    TERMINATOR,
                ) {
                    #rt::DfaSpanOutcome::Found(start, end) => {
                        ::core::option::Option::Some((start, end))
                    }
                    #rt::DfaSpanOutcome::NoMatch => ::core::option::Option::None,
                    #rt::DfaSpanOutcome::Quit => {
                        run_from(bytes, from).map(|(start, end, _)| (start, end))
                    }
                }
            }

            #[inline]
            pub fn run_from(bytes: &[u8], from: usize) -> ::core::option::Option<(usize, usize, Caps)> {
                #length_gate
                #required_guard
                #memo_decl
                let (start, expected_end) = match #rt::dfa_try_find_span(
                    &f_tables(),
                    &r_tables(),
                    bytes,
                    from,
                    TERMINATOR,
                ) {
                    #rt::DfaSpanOutcome::Found(start, end) => (start, end),
                    #rt::DfaSpanOutcome::NoMatch => return ::core::option::Option::None,
                    #rt::DfaSpanOutcome::Quit => {
                        return #run_forward::<NCAPS, _, _>(
                            bytes,
                            #utf8_lit,
                            from,
                            #next_start_arg,
                            #forward_entry_arg,
                        );
                    }
                };
                let mut caps: Caps = [::core::option::Option::None; NCAPS];
                if let ::core::option::Option::Some(end) = (#entry_arg)(bytes, &mut caps, start)
                    && end == expected_end
                {
                    return ::core::option::Option::Some((start, end, caps));
                }
                // A disagreement is a DFA defect, not permission to change the
                // answer. Preserve semantics by rerunning the ordinary search.
                #run_forward::<NCAPS, _, _>(
                    bytes,
                    #utf8_lit,
                    from,
                    #next_start_arg,
                    #forward_entry_arg,
                )
            }
        }
    } else if let Some((_, span_module)) = &span_matcher {
        quote! {
            #[inline]
            pub fn run_span_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize)> {
                super::#span_module::run_from(bytes, from)
            }

            #[inline]
            pub fn run_from(bytes: &[u8], from: usize) -> ::core::option::Option<(usize, usize, Caps)> {
                #length_gate
                #required_guard
                #memo_decl
                #run_forward::<NCAPS, _, _>(bytes, #utf8_lit, from, #next_start_arg, #forward_entry_arg)
            }
        }
    } else {
        quote! {
            #[inline]
            pub fn run_from(bytes: &[u8], from: usize) -> ::core::option::Option<(usize, usize, Caps)> {
                #length_gate
                #required_guard
                #memo_decl
                #run_forward::<NCAPS, _, _>(bytes, #utf8_lit, from, #next_start_arg, #forward_entry_arg)
            }
        }
    };
    let shared_memo_count = em.memo
        && opts.capture_count == 0
        && !opts.right_to_left
        && hybrid_dfa.is_none()
        && span_matcher.is_none();
    let guarded_count = !required_count_guard.is_empty()
        && (!em.memo || opts.capture_count == 0)
        && !opts.right_to_left
        && hybrid_dfa.is_none()
        && span_matcher.is_none();
    let custom_count = shared_memo_count || guarded_count;
    let count_fn = if shared_span_count && let Some((_, span_module)) = &span_matcher {
        quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                super::#span_module::count(bytes)
            }
        }
    } else if custom_count {
        quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #required_count_guard
                #memo_decl
                #rt::count_spans(bytes, #utf8_lit, MIN_LEN, |bytes, from| {
                    #run_forward::<NCAPS, _, _>(
                        bytes,
                        #utf8_lit,
                        from,
                        #next_start_arg,
                        #forward_entry_arg,
                    )
                    .map(|(start, end, _)| (start, end))
                })
            }
        }
    } else {
        TokenStream::new()
    };
    let capture_prefilter = opts.capture_count > 0
        && !opts.right_to_left
        && hybrid_dfa.is_none()
        && span_matcher.is_none()
        && matches!(strategy, SearchStrategy::Literals);
    let capture_required_guard = capture_prefilter
        .then(|| {
            required_ascii_bytes(root)
                .into_iter()
                .min_by_key(|&byte| byte_freq(byte))
        })
        .flatten()
        .map_or_else(TokenStream::new, |byte| {
            let byte = Literal::u8_suffixed(byte);
            quote! {
                if !#rt::contains_byte(bytes, from, #byte) {
                    return ::core::option::Option::None;
                }
            }
        });
    let run_captures_from = capture_prefilter.then(|| {
        let candidate = if em.fuse_run_end && fused_entry.is_some() {
            quote! {
                let (candidate, _) = scan(bytes, from)?;
            }
        } else {
            quote! {
                let candidate = scan(bytes, from)?;
            }
        };
        quote! {
            #[inline]
            pub fn run_captures_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                #capture_required_guard
                let scan = #next_start_arg;
                #candidate
                run_from(bytes, candidate)
            }
        }
    });

    let regex_impl = emit_regex_impl(
        &type_ident,
        rt,
        &module,
        if opts.right_to_left {
            RegexImplShape::Backward
        } else if span_matcher.is_some() && shared_span_count {
            RegexImplShape::ForwardSpanMemo
        } else if hybrid_dfa.is_some() || span_matcher.is_some() {
            RegexImplShape::ForwardSpan
        } else if capture_prefilter {
            RegexImplShape::ForwardPrefilter
        } else if custom_count {
            RegexImplShape::ForwardMemo
        } else {
            RegexImplShape::Forward
        },
        opts.bytes,
        !names.is_empty(),
    );
    let push_type = emit_push_type(&type_ident, vis, rt, opts.bytes, opts.push);

    let pattern_lit = &opts.pattern;
    let capture_names = capture_names_array(opts.capture_count, &opts.capture_names);

    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(&opts.pattern));
    let span_defs = span_matcher
        .as_ref()
        .map(|(tokens, _)| tokens)
        .cloned()
        .unwrap_or_default();
    let facts = CodegenFacts {
        strategy: if hybrid_dfa.is_some() {
            SearchStrategy::Dfa
        } else {
            strategy
        },
        memoized: em.memo,
        fused_leading_run: fused_entry.is_some(),
        emitted_funcs: em.funcs.len(),
        alternation_switches: em.alternation_switches,
    };
    let tokens = quote! {
        #span_defs
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = #ncaps;
            pub const MIN_LEN: usize = #min_len_const;
            pub const NGROUPS: usize = #ngroups;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> = #static_ngroups;
            pub const PATTERN: &str = #pattern_lit;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            #ctx_def
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] = #capture_names;

            #name_index_fn
            #dfa_tables_def
            #( #funcs )*

            #next_start_def

            /// Run the matcher starting exactly at byte position `start`.
            #[inline]
            pub fn entry(bytes: &[u8], caps: &mut Caps, #memo_param start: usize) -> ::core::option::Option<usize> {
                #entry_body
            }

            #run_from
            #run_captures_from
            #count_fn
        }

        #regex_impl
        #push_type
    };
    (tokens, facts)
}
