//! Matcher trait-impl, push-type, and pure/folded literal-set helpers.

use super::*;

/// Build the `&[Option<&str>]` capture-names table (indexed by group number; index
/// 0 is the whole match, always `None`).
/// A `&'static [char]` literal for a dialect's line-terminator set.
pub(in crate::emit) fn char_slice(chars: &[char]) -> TokenStream {
    let chars = chars.iter().copied().map(Literal::character);
    quote! { &[#(#chars),*] }
}

pub(in crate::emit) fn capture_names_array(
    capture_count: u32,
    names: &FastHashMap<String, u32>,
) -> TokenStream {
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
/// Resolve a capture-group name to its group index, at compile time.
///
/// A pattern with no named groups emits nothing at all and inherits the
/// runtime's resolver through [`emit_regex_impl`]: the majority of matchers
/// have no names, and making every one of them carry a stub that always
/// misses cost 180 bytes of generated source apiece for no benefit.
///
/// Resolving a name is a compile-time problem, so it is solved at compile
/// time: a `match` over the literal names is lowered by rustc to a switch on
/// length and a `memcmp` per surviving candidate.
///
/// Shared by every emitter that produces a whole matcher module rather than
/// only by the general one, so that a pattern lowered through an automaton
/// tier answers `Captures::name` the same way the continuation-passing
/// lowering does. Before it was shared, those tiers silently reported every
/// name as missing.
pub(in crate::emit) fn emit_name_index(capture_names: &FastHashMap<String, u32>) -> TokenStream {
    if capture_names.is_empty() {
        return TokenStream::new();
    }
    let mut names: Vec<(&String, &u32)> = capture_names.iter().collect();
    names.sort_by_key(|(_, n)| **n);
    let name_arms = names.iter().map(|(name, num)| {
        let s = name.as_str();
        let n = Literal::usize_unsuffixed(**num as usize);
        quote! { #s => ::core::option::Option::Some(#n), }
    });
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
}

pub(in crate::emit) fn emit_regex_impl(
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
        RegexImplShape::ForwardCount => {
            quote! { #rt::impl_regex!(@ltr_count #type_ident, #module, #hay, #utf8 #names); }
        }
        RegexImplShape::ForwardOperations => {
            quote! { #rt::impl_regex!(@ltr_operations #type_ident, #module, #hay, #utf8 #names); }
        }
        RegexImplShape::ForwardOperationsCount => {
            quote! {
                #rt::impl_regex!(@ltr_operations_count #type_ident, #module, #hay, #utf8 #names);
            }
        }
        RegexImplShape::ForwardReset => {
            quote! { #rt::impl_regex!(@ltr_reset #type_ident, #module, #hay, #utf8 #names); }
        }
        RegexImplShape::ForwardPrefilter => {
            quote! { #rt::impl_regex!(@ltr_prefilter #type_ident, #module, #hay, #utf8 #names); }
        }
        RegexImplShape::ForwardPrefilterCount => {
            quote! { #rt::impl_regex!(@ltr_prefilter_count #type_ident, #module, #hay, #utf8 #names); }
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
        RegexImplShape::ForwardSpanOperations => {
            quote! { #rt::impl_regex!(@ltr_span_operations #type_ident, #module, #hay, #utf8 #names); }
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
pub(in crate::emit) fn emit_push_type(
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
pub(in crate::emit) enum RegexImplShape {
    /// The general forward engine.
    Forward,
    /// A forward engine with an independently selected count entry point.
    ForwardCount,
    /// A forward engine with independently selected boolean/span/capture
    /// entry points.
    ForwardOperations,
    /// A forward engine with independently selected operations and count.
    ForwardOperationsCount,
    /// The general forward engine for a pattern containing `\K`, which also
    /// sets `Regex::MATCH_START_RESET`.
    ForwardReset,
    /// A forward engine that checks its start prefilter before capture recovery.
    ForwardPrefilter,
    /// A capture-prefilter engine with an independently selected count path.
    ForwardPrefilterCount,
    /// A capture-free forward engine whose count path shares failure memoization.
    ForwardMemo,
    /// A forward engine with a cheaper whole-span path than capture recovery.
    ForwardSpan,
    /// A large forward span engine whose count path retains failure memoization.
    ForwardSpanMemo,
    /// A span engine with separate public capture and unfiltered count drivers.
    ForwardSpanOperations,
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
pub(super) fn has_case_variant(c: char) -> bool {
    c.is_ascii_alphabetic() || c.to_lowercase().ne(c.to_uppercase())
}

/// The case sensitivity a run of plain literal characters demands: `Some(false)`
/// if at least one of them would read differently when folded, `None` if they are
/// all caseless and so compatible with either mode.
pub(super) fn literal_sensitivity(s: &str) -> Option<bool> {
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
pub(super) fn pure_literal_parts(node: &Node) -> Option<(String, Option<bool>)> {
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

pub(super) struct UnicodeFoldedAlternationCount {
    pub(super) prefixes: Vec<Vec<u8>>,
    pub(super) masks: Vec<u64>,
    pub(super) branches: Vec<Vec<Vec<String>>>,
}

pub(super) fn unicode_folded_alternation_count(
    root: &Node,
) -> Option<UnicodeFoldedAlternationCount> {
    const MAX_PREFIXES: usize = 64;
    fn classes(node: &Node) -> Option<Vec<Vec<String>>> {
        let nodes = match node {
            Node::Concatenate(nodes) => nodes.as_slice(),
            node => slice::from_ref(node),
        };
        let mut out = Vec::new();
        for node in nodes {
            let chars = match node {
                Node::One(character) => vec![vec![character.to_string()]],
                Node::Multi(text) => text.chars().map(|c| vec![c.to_string()]).collect(),
                Node::Set(class) if !class.negated && !class.has_ops() => {
                    let mut variants = Vec::new();
                    for item in &class.items {
                        let ClassItem::Range(lo, hi) = item else {
                            return None;
                        };
                        for point in (*lo as u32)..=(*hi as u32) {
                            variants.push(char::from_u32(point)?.to_string());
                            if variants.len() > 4 {
                                return None;
                            }
                        }
                    }
                    vec![variants]
                }
                _ => return None,
            };
            out.extend(chars);
            if out.len() > 48 {
                return None;
            }
        }
        (out.len() >= 3 && out.iter().all(|class| !class.is_empty())).then_some(out)
    }

    let Node::Alternate(alternatives) = root else {
        return None;
    };
    if !(2..=64).contains(&alternatives.len()) {
        return None;
    }
    let mut plan = UnicodeFoldedAlternationCount {
        prefixes: Vec::new(),
        masks: Vec::new(),
        branches: Vec::new(),
    };
    for (branch, alternative) in alternatives.iter().enumerate() {
        let classes = classes(alternative)?;
        if !classes[..2].iter().any(|class| class.len() > 1) {
            return None;
        }
        for first in &classes[0] {
            for second in &classes[1] {
                let pair = format!("{first}{second}");
                let prefix = pair.as_bytes().get(..4)?.to_vec();
                if let Some(index) = plan.prefixes.iter().position(|p| p == &prefix) {
                    plan.masks[index] |= 1u64 << branch;
                } else {
                    plan.prefixes.push(prefix);
                    plan.masks.push(1u64 << branch);
                    if plan.prefixes.len() > MAX_PREFIXES {
                        return None;
                    }
                }
            }
        }
        plan.branches.push(classes);
    }
    Some(plan)
}

/// Return the whole node as a plain literal plus case-folding flag, or `None` if
/// any part is non-literal or the parts disagree about case.
pub(in crate::emit) fn pure_literal(node: &Node) -> Option<(String, bool)> {
    pure_literal_parts(node).map(|(s, ci)| (s, ci.unwrap_or(false)))
}

pub(in crate::emit) fn optional_literal_count_prefixes(root: &Node) -> Option<Vec<String>> {
    let Node::Concatenate(children) = root else {
        return None;
    };
    let [Node::Anchor(AnchorKind::Beginning), optional, suffix @ ..] = children.as_slice() else {
        return None;
    };
    if !matches!(
        optional,
        Node::Loop { min: 0, max: 1, .. } | Node::SingleLoop { min: 0, max: 1, .. }
    ) {
        return None;
    }
    let (prefixes, false) = leading_literal_set(&Node::concat(suffix.to_vec()))? else {
        return None;
    };
    let prefix = Node::concat(vec![
        optional.clone(),
        Node::alternate(prefixes.into_iter().map(Node::Multi).collect()),
    ]);
    let (prefixes, false) = as_pure_literal_set(&prefix)?.into_parts() else {
        return None;
    };
    prefixes
        .iter()
        .all(|prefix| prefix.chars().count() > 1)
        .then_some(prefixes)
}

pub(super) fn anchored_zero_run_count_guard(
    root: &Node,
    opts: &EmitContext,
    em: &Emitter,
) -> TokenStream {
    let guard = || -> Option<TokenStream> {
        if !opts.heuristics || opts.bytes || opts.right_to_left {
            return None;
        }
        let Node::Concatenate(parts) = peel_capture(root) else {
            return None;
        };
        let [
            Node::Anchor(AnchorKind::Beginning),
            prefix,
            literals,
            suffix @ ..,
        ] = parts.as_slice()
        else {
            return None;
        };
        let Node::SingleLoop { unit, min: 0, .. } = peel_capture(prefix) else {
            return None;
        };
        let (literals, false) = as_pure_literal_set(peel_capture(literals))?.into_parts() else {
            return None;
        };
        if literals.is_empty()
            || literals.len() > MAX_ANCHORED_LITERALS
            || literals.iter().any(|literal| literal.len() < 2)
        {
            return None;
        }
        let suffix = Node::concat(suffix.to_vec());
        if node_nullable(&suffix) {
            return None;
        }
        let classes = first_chars(&suffix).filter(|classes| !classes.is_empty())?;
        if classes.iter().any(class_is_universal) {
            return None;
        }
        let checks = literals
            .iter()
            .map(|literal| {
                let literal = Literal::byte_string(literal.as_bytes());
                let read = em.read_char(&quote! { #literal.len() });
                let tests = classes
                    .iter()
                    .map(|class| em.class_test(class, &quote! { ch }));
                quote! {
                    {
                        if bytes.starts_with(#literal) && bytes.len() > #literal.len() {
                            #read
                            #(#tests)||*
                        } else {
                            false
                        }
                    }
                }
            })
            .collect::<Vec<_>>();
        let read = em.read_char(&quote! { 0 });
        let test = em.unit_test(unit, &quote! { ch });
        Some(quote! {
            if !bytes.is_empty() {
                #read
                if !(#test) {
                    let anchored_zero_run_matches = #(#checks)||*;
                    if !anchored_zero_run_matches {
                        return 0;
                    }
                }
            }
        })
    };
    guard().unwrap_or_default()
}

pub(super) fn count_neutral_lazy_edges(root: &Node, bytes: bool) -> Option<Node> {
    fn peel(mut node: &Node) -> &Node {
        while let Node::Capture { child, .. } = node {
            node = child;
        }
        node
    }

    fn lazy_unit(node: &Node) -> bool {
        matches!(
            peel(node),
            Node::SingleLoop {
                min: 0,
                kind: LoopKind::Lazy,
                ..
            }
        )
    }

    if bytes {
        return None;
    }
    let Node::Concatenate(children) = peel(root) else {
        return None;
    };
    let leading = children.iter().take_while(|child| lazy_unit(child)).count();
    let kept = &children[leading..];
    let trailing = kept
        .iter()
        .rev()
        .take_while(|child| lazy_unit(child))
        .count();
    if leading == 0 && trailing == 0 {
        return None;
    }
    let stripped = Node::concat(kept[..kept.len() - trailing].to_vec());
    (!node_nullable(&stripped) && super::dfa::position_independent(&stripped, true))
        .then_some(stripped)
}

/// Return the literal set with the same count after count-neutral edge loops.
///
/// Common leading lazy single-unit loops preserve literal search order.
/// Trailing lazy loops consume nothing. Other nullable suffixes must not
/// consume any literal start.
pub(in crate::emit) fn count_neutral_literal_set(
    root: &Node,
    bytes: bool,
) -> Option<RequiredLiteralSet> {
    fn nullable_unit(node: &Node) -> Option<(SingleUnit, LoopKind)> {
        match node {
            Node::SingleLoop {
                unit, min: 0, kind, ..
            } => Some((unit.clone(), *kind)),
            Node::Loop {
                child,
                min: 0,
                kind,
                ..
            } => match child.as_ref() {
                Node::One(character) => Some((SingleUnit::One(*character), *kind)),
                Node::Notone(character) => Some((SingleUnit::Notone(*character), *kind)),
                Node::Set(class) => Some((SingleUnit::Set(class.clone()), *kind)),
                _ => None,
            },
            _ => None,
        }
    }

    fn strip(node: &Node, units: &mut Vec<(SingleUnit, LoopKind)>) -> Node {
        match node {
            Node::Capture { child, .. } => strip(child, units),
            Node::Alternate(branches) => {
                Node::alternate(branches.iter().map(|branch| strip(branch, units)).collect())
            }
            Node::Concatenate(children) => {
                let mut kept = children.as_slice();
                while let [rest @ .., last] = kept
                    && let Some(unit) = nullable_unit(last)
                {
                    units.push(unit);
                    kept = rest;
                }
                let mut kept = kept.to_vec();
                if let Some(last) = kept.pop() {
                    kept.push(strip(&last, units));
                }
                Node::concat(kept)
            }
            node => node.clone(),
        }
    }

    let prefix_trimmed = count_neutral_lazy_edges(root, bytes);
    let mut units = Vec::new();
    let stripped = strip(prefix_trimmed.as_ref().unwrap_or(root), &mut units);
    if units.is_empty() && prefix_trimmed.is_none() {
        return None;
    }
    let literals = as_pure_literal_set(&stripped)?;
    let consumes = |unit: &SingleUnit, character: char| match unit {
        SingleUnit::One(expected) => *expected == character,
        SingleUnit::Notone(excluded) => *excluded != character,
        SingleUnit::Set(class) => class.contains(character),
    };
    (!literals.case_insensitive
        && literals.sequence.original.iter().all(|literal| {
            literal.chars().next().is_some_and(|first| {
                units
                    .iter()
                    .all(|(unit, kind)| *kind == LoopKind::Lazy || !consumes(unit, first))
            })
        }))
    .then_some(literals)
}

/// Return uniform-sensitivity literal alternatives for direct Aho-Corasick/Teddy
/// matching, or `None` when verification would be needed.
pub(in crate::emit) fn as_pure_literal_set(root: &Node) -> Option<RequiredLiteralSet> {
    literal_set_expansion(root, 4_096, false)
}

#[expect(
    clippy::option_option,
    reason = "the outer option reports applicability and the inner option reports a match or retained node"
)]
pub(super) fn literal_set_expansion(
    root: &Node,
    limit: usize,
    exact_ascii_classes: bool,
) -> Option<RequiredLiteralSet> {
    fn merge_sensitivity(a: Option<bool>, b: Option<bool>) -> Option<Option<bool>> {
        match (a, b) {
            (Some(x), Some(y)) if x != y => None,
            (None, value) | (value, None) => Some(value),
            (value, _) => Some(value),
        }
    }
    fn atomic_repetition_is_expandable(
        base: &[(String, Option<bool>)],
        following: &[&Node],
    ) -> bool {
        if following.is_empty()
            || base.iter().any(|(literal, _)| literal.is_empty())
            || base.iter().enumerate().any(|(index, (left, _))| {
                base[index + 1..].iter().any(|(right, _)| {
                    left.starts_with(right.as_str()) || right.starts_with(left.as_str())
                })
            })
        {
            return false;
        }
        for node in following {
            match crate::reduce::adjacent_required_set(node, Dir::Forward) {
                crate::reduce::FirstSet::Nullable(set) => {
                    if set.is_some_and(|set| {
                        base.iter().any(|(literal, _)| {
                            literal
                                .chars()
                                .next()
                                .is_some_and(|character| set.contains(character))
                        })
                    }) {
                        return false;
                    }
                }
                crate::reduce::FirstSet::Required(Some(set)) => {
                    return base.iter().all(|(literal, _)| {
                        literal
                            .chars()
                            .next()
                            .is_some_and(|character| !set.contains(character))
                    });
                }
                crate::reduce::FirstSet::Required(None) | crate::reduce::FirstSet::Unknown => {
                    return false;
                }
            }
        }
        true
    }
    fn expand(
        node: &Node,
        limit: usize,
        following: &[&Node],
        exact_ascii_classes: bool,
    ) -> Option<Vec<(String, Option<bool>)>> {
        fn repeated(
            base: &[(String, Option<bool>)],
            min: u32,
            max: u32,
            kind: LoopKind,
            limit: usize,
            atomic_expandable: bool,
        ) -> Option<Vec<(String, Option<bool>)>> {
            if max == INFINITE
                || (kind == LoopKind::Atomic
                    && (min != max || base.len() > 1)
                    && !atomic_expandable)
            {
                return None;
            }
            let min = usize::try_from(min).ok()?;
            let max = usize::try_from(max).ok()?;
            if min > max
                || max > limit
                || base.is_empty()
                || (min != max && max > 1 && base.iter().any(|(literal, _)| literal.is_empty()))
            {
                return None;
            }
            let mut width = 1usize;
            let mut outputs = usize::from(min == 0);
            for count in 1..=max {
                width = width.checked_mul(base.len())?;
                if width > limit {
                    return None;
                }
                if count >= min {
                    outputs = outputs.checked_add(width)?;
                    if outputs > limit {
                        return None;
                    }
                }
            }
            let mut out = Vec::with_capacity(outputs);
            let mut pending = vec![(String::new(), None, 0usize, true)];
            while let Some((text, ci, count, visit)) = pending.pop() {
                if !visit {
                    out.push((text, ci));
                    continue;
                }
                // A repetition's stop choice is inside each child choice, not
                // outside all choices at the same count. Preserve that DFS
                // priority when replacing it with ordered literal alternatives.
                if kind != LoopKind::Lazy && count >= min {
                    pending.push((text.clone(), ci, count, false));
                }
                if count < max {
                    for (right, right_ci) in base.iter().rev() {
                        let next_ci = merge_sensitivity(ci, *right_ci)?;
                        let mut next = String::with_capacity(text.len() + right.len());
                        next.push_str(&text);
                        next.push_str(right);
                        pending.push((next, next_ci, count + 1, true));
                    }
                }
                if kind == LoopKind::Lazy && count >= min {
                    pending.push((text, ci, count, false));
                }
            }
            Some(out)
        }

        if let Some(literal) = pure_literal_parts(node)
            && (!exact_ascii_classes || literal.1 != Some(true))
        {
            return Some(vec![literal]);
        }
        match node {
            Node::Empty => Some(vec![(String::new(), None)]),
            Node::Capture { child, .. } => expand(child, limit, following, exact_ascii_classes),
            // An atomic alternation is not the union of its branches once a
            // suffix follows it: `(?>foo|foob)ar` must not match `foobar`.
            // The early `pure_literal_parts` check above still accepts an
            // atomic group whose body has exactly one deterministic spelling.
            Node::Atomic(_) => None,
            // A case-fold class collapses to the *one* case-insensitive
            // literal its ASCII members share -- but only while every member
            // is ASCII. The folded literal kernels this expansion feeds fold
            // with `b | 0x20` and `eq_ignore_ascii_case`
            // (`helpers::simd::ci_substring`, `helpers::literal::ci_literal_set`),
            // so a non-ASCII member is not a case of anything they can scan
            // for: it has to become an alternative of its own, and each one
            // multiplies through the surrounding concatenation.
            //
            // That is a worse matcher than the one the pattern would
            // otherwise get, not a better one, because the ordinary route's
            // `next_start` already searches a folded literal with a *single*
            // vectorized needle. Greek `(?i)AB` expanded to six alternatives
            // and lost its SIMD scan to a per-position folded compare --
            // `unicode/case-fold` rose 547x -- and `(?i)holmes[ ,.]`, whose
            // `s` folds to include the long s, expanded to six and rose 7.8x
            // where one `CiSubstring` needle had answered it.
            //
            // So a class with any non-ASCII member declines the expansion and
            // the pattern keeps the folded-needle scan.
            Node::Set(class) if set_as_case_fold(class).is_some() => {
                if exact_ascii_classes && class_can_match_non_ascii(class) {
                    return None;
                }
                let mut out = Vec::new();
                let mut ascii = None;
                for item in &class.items {
                    let ClassItem::Range(lo, hi) = item else {
                        return None;
                    };
                    for value in (*lo as u32)..=(*hi as u32) {
                        let character = char::from_u32(value)?;
                        if exact_ascii_classes {
                            out.push((
                                character.to_string(),
                                literal_sensitivity(&character.to_string()),
                            ));
                        } else if character.is_ascii_alphabetic() {
                            ascii = Some(character.to_ascii_lowercase());
                        } else {
                            out.push((character.to_string(), Some(true)));
                        }
                        if out.len() > limit || out.len() > 3 {
                            return None;
                        }
                    }
                }
                if let Some(character) = ascii {
                    out.insert(0, (character.to_string(), Some(true)));
                }
                (!out.is_empty()).then_some(out)
            }
            Node::Set(class) if !class.negated && !class.has_ops() => {
                if exact_ascii_classes && class_can_match_non_ascii(class) {
                    return None;
                }
                let mut out = Vec::new();
                for item in &class.items {
                    let ClassItem::Range(lo, hi) = item else {
                        return None;
                    };
                    for value in (*lo as u32)..=(*hi as u32) {
                        let character = char::from_u32(value)?;
                        out.push((
                            character.to_string(),
                            literal_sensitivity(&character.to_string()),
                        ));
                        if out.len() > limit || out.len() > 3 {
                            return None;
                        }
                    }
                }
                (!out.is_empty()).then_some(out)
            }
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
                let base = expand(&unit, limit, &[], exact_ascii_classes)?;
                let atomic_expandable =
                    *kind != LoopKind::Atomic || atomic_repetition_is_expandable(&base, following);
                repeated(&base, *min, *max, *kind, limit, atomic_expandable)
            }
            Node::Loop {
                child,
                min,
                max,
                kind,
            } => {
                let base = expand(child, limit, &[], exact_ascii_classes)?;
                let atomic_expandable =
                    *kind != LoopKind::Atomic || atomic_repetition_is_expandable(&base, following);
                repeated(&base, *min, *max, *kind, limit, atomic_expandable)
            }
            Node::Alternate(branches) => {
                let mut out = Vec::new();
                for branch in branches {
                    let expanded = expand(branch, limit, following, exact_ascii_classes)?;
                    if out.len().checked_add(expanded.len())? > limit {
                        return None;
                    }
                    out.extend(expanded);
                }
                Some(out)
            }
            Node::Concatenate(children) => {
                let mut out = vec![(String::new(), None)];
                for (index, child) in children.iter().enumerate() {
                    let mut child_following =
                        Vec::with_capacity(children.len() - index - 1 + following.len());
                    child_following.extend(children[index + 1..].iter());
                    child_following.extend_from_slice(following);
                    let right = expand(child, limit, &child_following, exact_ascii_classes)?;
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

    let direct = match root {
        Node::One(character) => Some(vec![character.to_string()]),
        Node::Multi(literal) => Some(vec![literal.clone()]),
        Node::Alternate(branches) => branches
            .iter()
            .map(|branch| match branch {
                Node::One(character) => Some(character.to_string()),
                Node::Multi(literal) => Some(literal.clone()),
                _ => None,
            })
            .collect::<Option<Vec<_>>>(),
        _ => None,
    };
    if let Some(literals) = direct {
        if exact_ascii_classes && literals.len() > limit {
            return None;
        }
        return RequiredLiteralSet::exact(literals, false);
    }

    let expanded = expand(root, limit, &[], exact_ascii_classes)?;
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
    RequiredLiteralSet::exact(lits, demanded_ci.unwrap_or(false))
}

fn exact_literal_text(node: &Node) -> Option<String> {
    match node {
        Node::One(ch) => Some(ch.to_string()),
        Node::Multi(text) if !text.is_empty() => Some(text.clone()),
        _ => None,
    }
}

fn mandatory_repeat_char(node: &Node) -> Option<char> {
    match node {
        Node::SingleLoop {
            unit: crate::ast::SingleUnit::One(ch),
            min,
            ..
        } if *min > 0 => Some(*ch),
        _ => None,
    }
}

pub(super) fn longest_mandatory_literal(node: &Node) -> Option<String> {
    if let Some((literal, case_insensitive)) = pure_literal(node) {
        return (!case_insensitive && !literal.is_empty()).then_some(literal);
    }
    match node {
        Node::Capture { child, .. } | Node::Atomic(child) => longest_mandatory_literal(child),
        Node::Concatenate(children) => {
            let mut best = children
                .iter()
                .filter_map(longest_mandatory_literal)
                .max_by_key(String::len);
            for pair in children.windows(2) {
                let combined = if let (Some(ch), Some(text)) = (
                    mandatory_repeat_char(&pair[0]),
                    exact_literal_text(&pair[1]),
                ) {
                    let mut s = String::with_capacity(ch.len_utf8() + text.len());
                    s.push(ch);
                    s.push_str(&text);
                    Some(s)
                } else if let (Some(text), Some(ch)) = (
                    exact_literal_text(&pair[0]),
                    mandatory_repeat_char(&pair[1]),
                ) {
                    let mut s = String::with_capacity(text.len() + ch.len_utf8());
                    s.push_str(&text);
                    s.push(ch);
                    Some(s)
                } else {
                    None
                };
                if let Some(candidate) = combined
                    && best.as_ref().is_none_or(|b| candidate.len() > b.len())
                {
                    best = Some(candidate);
                }
            }
            best
        }
        Node::Alternate(branches) => {
            let (first, rest) = branches.split_first()?;
            let literal = longest_mandatory_literal(first)?;
            rest.iter()
                .all(|branch| {
                    longest_mandatory_literal(branch).as_deref() == Some(literal.as_str())
                })
                .then_some(literal)
        }
        Node::Loop { child, min, .. } if *min > 0 => longest_mandatory_literal(child),
        _ => None,
    }
}

/// The literal sets that runs of adjacent concatenation children spell
/// together, such as `{sk-, rk-}` for `(?:sk|rk)-`.
///
/// Each run holds at least two children that are each an exact literal set
/// and never empty, so every match spells one product of the run. A product
/// rejects more text than the set of any one child, so it is the better
/// guard. A run stops before its product grows past the size that the guard
/// anchors on rare bytes, because a larger set searches slower than the single
/// required class it would displace.
pub(super) fn adjacent_literal_products(children: &[Node]) -> Vec<Vec<String>> {
    const MAX_PRODUCT: usize = MAX_ANCHORED_LITERALS;
    const MAX_RUN: usize = 8;
    const PREFIX_TRUNC_LEN: usize = 3;
    let exact = |node: &Node| {
        !node_nullable(node) && as_pure_literal_set(node).is_some_and(|set| !set.case_insensitive)
    };
    let mut products = Vec::new();
    let mut start = 0;
    while start < children.len() {
        if !exact(&children[start]) {
            start += 1;
            continue;
        }
        let mut best = None;
        let mut end = start + 1;
        while end < children.len() && end - start < MAX_RUN && exact(&children[end]) {
            let Some(set) = as_pure_literal_set(&Node::Concatenate(children[start..=end].to_vec()))
            else {
                break;
            };
            if set.case_insensitive || set.sequence.original.len() > MAX_PRODUCT {
                break;
            }
            best = Some(set.sequence.original);
            end += 1;
        }
        if let Some(mut literals) = best {
            literals.sort();
            literals.dedup();
            products.push(literals);
        } else if end < children.len() && exact(&children[end]) {
            // Full Cartesian product exceeded `MAX_PRODUCT`; build a prefix-truncated
            // set up to `PREFIX_TRUNC_LEN` bytes so already-long prefixes stop multiplying.
            let mut acc: Vec<String> = Vec::new();
            let mut ok = true;
            let mut run_end = start;
            while run_end < children.len() && run_end - start < MAX_RUN {
                let Some(set) = as_pure_literal_set(&children[run_end]) else {
                    break;
                };
                if node_nullable(&children[run_end])
                    || set.case_insensitive
                    || !set.sequence.original.iter().all(|s| s.is_ascii())
                {
                    break;
                }
                let pieces = set.sequence.original;
                if acc.is_empty() {
                    acc = pieces
                        .into_iter()
                        .map(|s| s[..s.len().min(PREFIX_TRUNC_LEN)].to_string())
                        .collect();
                } else {
                    let mut next_acc = Vec::new();
                    for prefix in &acc {
                        if prefix.len() >= PREFIX_TRUNC_LEN {
                            next_acc.push(prefix.clone());
                            continue;
                        }
                        let need = PREFIX_TRUNC_LEN - prefix.len();
                        for piece in &pieces {
                            let mut combined = String::with_capacity(PREFIX_TRUNC_LEN);
                            combined.push_str(prefix);
                            combined.push_str(&piece[..piece.len().min(need)]);
                            next_acc.push(combined);
                        }
                    }
                    acc = next_acc;
                }
                acc.sort();
                acc.dedup();
                if acc.len() > MAX_PRODUCT {
                    ok = false;
                    break;
                }
                run_end += 1;
                if acc.iter().all(|s| s.len() >= PREFIX_TRUNC_LEN) {
                    break;
                }
            }
            if ok && acc.len() >= 2 && acc.iter().all(|s| s.len() >= PREFIX_TRUNC_LEN) {
                products.push(acc);
            }
            end = run_end;
        }
        start = end.max(start + 1);
    }
    products
}

pub(super) fn mandatory_literal_alternations(root: &Node) -> Vec<Vec<String>> {
    if let Some(literals) = as_pure_literal_set(root)
        && !literals.case_insensitive
        && literals.sequence.original.len() >= 2
    {
        let mut literals = literals.sequence.original;
        literals.sort();
        literals.dedup();
        return vec![literals];
    }

    match root {
        Node::Capture { child, .. } | Node::Atomic(child) => mandatory_literal_alternations(child),
        Node::Concatenate(children) => {
            let mut sets = Vec::new();
            for child in children {
                sets.extend(mandatory_literal_alternations(child));
            }
            sets.extend(adjacent_literal_products(children));
            sets.sort();
            sets.dedup();
            sets
        }
        Node::Alternate(branches) => {
            let Some((first, rest)) = branches.split_first() else {
                return Vec::new();
            };
            let mut common = mandatory_literal_alternations(first);
            for branch in rest {
                let branch_sets = mandatory_literal_alternations(branch);
                common.retain(|candidate| branch_sets.contains(candidate));
            }
            if let Some(mut literals) = branches
                .iter()
                .map(longest_mandatory_literal)
                .collect::<Option<Vec<_>>>()
            {
                literals.sort();
                literals.dedup();
                if literals.len() >= 2 && !common.contains(&literals) {
                    common.push(literals);
                }
            }
            common
        }
        Node::Loop { child, min, .. } if *min > 0 => mandatory_literal_alternations(child),
        _ => Vec::new(),
    }
}

/// The best set of ASCII literals, spelled by case-fold representatives, such
/// that every match contains a simple-fold spelling of one of them, when at
/// least one of them folds.
///
/// Each class in a literal must be one simple case-fold orbit or a pair of
/// ASCII case partners, so a simple-fold search finds every spelling the class
/// accepts. Case-sensitive characters join the same literal because a folded
/// search finds a superset of their spellings, which is all an existence gate
/// needs.
pub(in crate::emit) fn best_mandatory_folded_literal_set(root: &Node) -> Option<Vec<String>> {
    const MAX_LITERALS: usize = 16;
    const MIN_LEN: usize = 3;

    fn literal(node: &Node, out: &mut String, folded: &mut bool) -> bool {
        match node {
            Node::Empty => true,
            Node::One(character) => {
                out.push(*character);
                true
            }
            Node::Multi(text) => {
                out.push_str(text);
                true
            }
            Node::Set(class) => set_as_case_fold(class).is_some_and(|character| {
                out.push(character);
                *folded = true;
                true
            }),
            Node::Capture { child, .. } | Node::Atomic(child) => literal(child, out, folded),
            Node::Concatenate(children) => children.iter().all(|child| literal(child, out, folded)),
            _ => false,
        }
    }

    fn best(candidates: Vec<(Vec<String>, bool)>) -> Option<(Vec<String>, bool)> {
        candidates
            .into_iter()
            .filter(|(literals, _)| {
                literals.len() <= MAX_LITERALS
                    && literals
                        .iter()
                        .all(|literal| literal.len() >= MIN_LEN && literal.is_ascii())
            })
            .max_by_key(|(literals, _)| {
                (
                    literals.iter().map(String::len).min().unwrap_or(0),
                    Reverse(literals.len()),
                )
            })
    }

    fn candidates(node: &Node) -> Vec<(Vec<String>, bool)> {
        let mut text = String::new();
        let mut folded = false;
        if literal(node, &mut text, &mut folded) {
            return vec![(vec![canonical_folded_literal(&text)], folded)];
        }
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => candidates(child),
            Node::Loop { child, min, .. } if *min > 0 => candidates(child),
            Node::Concatenate(children) => {
                let mut out = Vec::new();
                let mut run = String::new();
                let mut run_folded = false;
                for child in children {
                    // An assertion consumes nothing, so the text around it is contiguous.
                    if matches!(child, Node::Boundary(_) | Node::Anchor(_)) {
                        continue;
                    }
                    let mut text = String::new();
                    let mut folded = false;
                    if literal(child, &mut text, &mut folded) {
                        run.push_str(&text);
                        run_folded |= folded;
                        continue;
                    }
                    if !run.is_empty() {
                        out.push((
                            vec![canonical_folded_literal(&mem::take(&mut run))],
                            run_folded,
                        ));
                    }
                    run_folded = false;
                    out.extend(candidates(child));
                }
                if !run.is_empty() {
                    out.push((vec![canonical_folded_literal(&run)], run_folded));
                }
                out
            }
            Node::Alternate(branches) => {
                let mut union = Vec::new();
                let mut union_folded = false;
                for branch in branches {
                    let Some((literals, folded)) = best(candidates(branch)) else {
                        return Vec::new();
                    };
                    union.extend(literals);
                    union_folded |= folded;
                }
                union.sort();
                union.dedup();
                vec![(union, union_folded)]
            }
            _ => Vec::new(),
        }
    }

    let mut candidates = candidates(root);
    candidates.retain(|(_, folded)| *folded);
    best(candidates).map(|(literals, _)| literals)
}

/// Whether every match of `root` spells one of a set of literals, apart from
/// the zero-width assertions around it.
///
/// A count of such a pattern already searches for those literals, so a gate
/// that searches for them first only repeats the search.
pub(super) fn assertion_wrapped_literal_set(root: &Node) -> bool {
    match root {
        Node::Capture { child, .. } | Node::Atomic(child) => assertion_wrapped_literal_set(child),
        Node::Concatenate(children) => {
            let mut consuming = children.iter().filter(|child| {
                !matches!(child, Node::Empty | Node::Anchor(_) | Node::Boundary(_))
            });
            if let (Some(child), None) = (consuming.next(), consuming.next()) {
                return assertion_wrapped_literal_set(child);
            }
            as_pure_literal_set(&relax_prefilter_atomicity(root)).is_some()
        }
        _ => as_pure_literal_set(&relax_prefilter_atomicity(root)).is_some(),
    }
}

pub(super) fn canonical_folded_literal(literal: &str) -> String {
    let mut compact = String::with_capacity(literal.len());
    for character in literal.chars() {
        let canonical = crate::case_fold::exceptional_fold_orbit(character)
            .and_then(|orbit| orbit.first().copied())
            .unwrap_or_else(|| {
                let mut lowercase = character.to_lowercase();
                let first = lowercase.next().unwrap_or(character);
                lowercase.next().map_or(first, |_| character)
            });
        compact.push(canonical);
    }
    compact
}

/// Whether a case-insensitive literal set has a vectorized scanner behind it,
/// which is what makes answering the whole pattern with one worth doing.
///
/// The folded kernels this route lowers to fold *ASCII*: `CiSubstring` probes
/// with `b | 0x20`, `CiLiteralSet` confirms with `eq_ignore_ascii_case`, and
/// `CiTeddy` builds its buckets the same way. A set whose folded form is ASCII
/// therefore gets a real SIMD scan, and `compact_folded_literals` -- the same
/// canonicalization `emit_literal_set_planned` applies -- is what decides
/// whether it has one: `secret` and `ſecret` fold to one ASCII needle, and the
/// route is exactly right for them.
///
/// Two folded sets have no scanner worth the route, and both decline:
///
/// - One that is still non-ASCII after folding, which lowers to a per-position
///   folded compare. Greek `(?i)AB` took the route and ran 547x slower than
///   the prefiltered matcher it displaced (`unicode/case-fold`).
/// - One that folds down to a *single* literal, which is not a set at all: the
///   alternatives existed only because a fold class was expanded, and one
///   `CiSubstring` needle in the ordinary route's `next_start` searches for the
///   literal they expanded from. `(?i)Sherlock Holmes` expands to four and ran
///   7.3x slower through the folded set kernel than through that needle
///   (`rebar/lit-casei-en`), and `(?i)status=201[ ]` 46x
///   (`prefilter/ci-substring-logs`).
///
/// A genuine alternation is unaffected, because folding leaves it a set:
/// `(?i)token|key|secret` folds to three distinct ASCII needles and keeps the
/// route it is good for.
///
/// A case-*sensitive* set is unaffected: `LiteralSet` searches raw bytes and
/// needs no folding at all.
pub(in crate::emit) fn folded_literals_have_a_scanner(
    literals: &[String],
    case_insensitive: bool,
) -> bool {
    if !case_insensitive {
        return true;
    }
    let compact = compact_folded_literals(literals);
    compact.len() >= 2 && compact.iter().all(|literal| literal.is_ascii())
}

pub(in crate::emit) fn compact_folded_literals(literals: &[String]) -> Vec<String> {
    let mut compact_literals = Vec::new();
    for literal in literals {
        let compact = canonical_folded_literal(literal);
        if !compact_literals.contains(&compact) {
            compact_literals.push(compact);
        }
    }
    compact_literals
}

pub(super) enum BoundaryLiteralCount {
    EndOnly {
        end: crate::ast::BoundaryKind,
        literals: Vec<String>,
    },
    Exact {
        start: crate::ast::BoundaryKind,
        end: crate::ast::BoundaryKind,
        literals: Vec<String>,
        ci: bool,
    },
    Verified {
        start: crate::ast::BoundaryKind,
        literals: Vec<String>,
        ci: bool,
    },
}

pub(super) struct BoundaryFixedClassBranch {
    pub(super) prefix: Vec<u8>,
    pub(super) suffix: Vec<SingleUnit>,
}
