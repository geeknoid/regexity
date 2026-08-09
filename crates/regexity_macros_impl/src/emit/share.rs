//! Finding the immutable data two members would each have emitted a copy of.
//!
//! # Why this is a token pass and not a plan pass
//!
//! The DFA tables are shared from the plan, because the plan holds the
//! artifact: two members with the same [`CompiledDfa`](crate::dfa::CompiledDfa)
//! emit the same tables, and that is decidable before a token exists. Nothing
//! else the emitter produces is like that. A class membership table, a needle
//! array or a capture-name list is *derived* during lowering, from state that is
//! not addressable beforehand, so the only place two of them can be compared is
//! after they have been emitted.
//!
//! Comparing emitted tokens is also the strongest form the comparison can take.
//! Two items whose token streams are identical are the same item: same name,
//! same type, same initializer, same attributes. There is no equivalence
//! judgement to get wrong.
//!
//! # What makes relocation safe
//!
//! A member's items live in a module that is a child of the batch module, and a
//! shared module is a *sibling* of it -- also a child of the batch module. Two
//! modules at the same depth resolve every path identically, with one
//! exception: a path naming an item that lives beside the original. So an item
//! is relocatable exactly when it names none of its module's other items, which
//! is checked here directly rather than assumed.
//!
//! # What is admitted
//!
//! Only a `static` whose type is built from primitives, whose size follows from
//! that type, and that is duplicated enough to clear [`MIN_SAVING`]. That is
//! not timidity about the rest; it is what the questions above actually allow:
//!
//! * a `const` has no storage. It is substituted at each use, so moving one
//!   moves tokens and removes no bytes. Relocating it would grow the generated
//!   source to shrink nothing.
//! * a `static` of an interior-mutable type -- every lazily-built engine this
//!   compiler emits is a `OnceLock` -- is not immutable data. Sharing one is
//!   rejected in [`super::batch`], for reasons that are about run time rather
//!   than about addressability, and the primitive-type rule is what enforces
//!   that here.
//! * an item emitted *inside* a function body is not a top-level item of the
//!   module and is not addressable from outside it. Hoisting one would mean
//!   rewriting a generated function body, which is a code transformation rather
//!   than a relocation, and this pass does not do those.
//!
//! # What that comes to in practice
//!
//! Every module-level item this compiler emits falls into one of these, and it
//! is worth having the list rather than the rule alone:
//!
//! | Item | Shape | |
//! | --- | --- | --- |
//! | `CAPTURE_NAMES` | `&[Option<&str>]` | admitted |
//! | `MEMBER` | `[bool; 256]`, a class membership table | admitted |
//! | `TERMINAL` | `[bool; 128]`, a validator's terminator set | admitted |
//! | `ANCHORED_PATH_TERMINALS` | `&[&[u8]]` | admitted |
//! | DFA class maps, transitions, EOI rows, start rows | `[u8]`/`[u16]`/`[u32]` | admitted, by [`super::batch`] from the plan |
//! | `NCAPS`, `NGROUPS`, `MIN_LEN`, `STATIC_NGROUPS`, `TERMINATOR` | scalar `const` | no storage |
//! | `PATTERN` | `const &str` | no storage; equal literals are merged anyway |
//! | `Caps` | `type` alias over the local `NCAPS` | not data, and not dependency-closed |
//! | `SCANNER_*_CELL`, `RUN`, `SET`, `CIFIND`, `FINDER`, `inner_substr_*` | `OnceLock<..>` | interior-mutable; see [`super::batch`] |
//! | `NEEDLES`, `ASCII`, `LITERALS` | arrays declared inside a `fn` | not top-level items |
//!
//! Unicode property and general-category tables appear nowhere in that list
//! because they are not emitted: generated code calls the runtime crate, so one
//! copy already serves every matcher in every batch.

use std::mem;

use crate::fast_hash::{FastHashMap, FastHashSet};

use proc_macro2::{Delimiter, Ident, Span, TokenStream, TokenTree};
use quote::quote;

/// What relocating an item has to take off before it is worth doing.
///
/// Not a cost in the object file -- a shared module and a `use` are free there
/// -- but sharing anything at all puts the members inside a batch module and
/// re-exports them, and that shows up in a path, a rustdoc page and a debugger.
/// A batch should not be restructured to save a pointer and a discriminant, so
/// the bar is a cache line: below that the saving is not worth being able to
/// see, and the flat layout is the better answer.
///
/// Applied to the *group*: an item's own size times the number of copies that
/// stop being emitted. An item whose size does not follow from its type counts
/// as zero and so never clears the bar, which is deliberate -- a saving that
/// cannot be stated is a saving that cannot be justified.
const MIN_SAVING: usize = 64;

/// The primitive types a shareable `static` may be built from.
///
/// The list is an allowlist rather than a denylist of interior-mutable types,
/// because a denylist is wrong the first time the runtime grows a type nobody
/// remembered to add to it. Anything unrecognized is left where it is.
const PRIMITIVE_TYPES: &[&str] = &[
    "bool", "char", "f32", "f64", "i8", "i16", "i32", "i64", "i128", "isize", "str", "u8", "u16",
    "u32", "u64", "u128", "usize",
];

/// Path segments a shareable `static`'s type may contain besides a primitive,
/// so that `::core::option::Option<&str>` is expressible.
const PRIMITIVE_PATHS: &[&str] = &["core", "option", "Option"];

/// One relocatable item: what to move, and what it is worth moving.
struct Candidate {
    /// The item's own name, which the replacement `use` has to import.
    name: Ident,
    /// The item's visibility as written, which the replacement `use` has to
    /// keep so that a `pub static` stays reachable from the matcher's `impl`.
    visibility: TokenStream,
    /// The item without that visibility, which is what gets relocated.
    body: TokenStream,
    /// Estimated `static` storage, in bytes. Zero for a shape whose size is not
    /// derivable from its type, which is reported as a shared item carrying no
    /// byte claim rather than as a guess.
    bytes: usize,
}

/// What the pass decided for one batch.
pub(super) struct DataSharePlan {
    /// The shared modules to emit beside the members, already named.
    pub(super) modules: Vec<TokenStream>,
    /// How many distinct items are emitted once instead of several times.
    pub(super) shared_items: usize,
    /// How many member-to-item borrowings there are, counting a member once
    /// per item it borrows.
    pub(super) borrowings: usize,
    /// The estimated `static` bytes the relocation removed: for each shared
    /// item, its size times the number of copies no longer emitted.
    pub(super) shared_bytes: usize,
    /// Per member, the items it no longer emits: the artifact's index in this
    /// plan's own numbering, and the name it is imported under.
    pub(super) borrowed: Vec<Vec<(usize, String)>>,
}

impl DataSharePlan {
    /// Whether anything is actually shared.
    pub(super) fn is_empty(&self) -> bool {
        self.modules.is_empty()
    }
}

/// Relocate every duplicated immutable data item out of `members`.
///
/// `members` is rewritten in place: a relocated item becomes a `use` of the
/// shared module. `runtime_paths` participates in the key so that two members
/// naming different runtimes are never merged, even in the impossible case that
/// their tokens agree.
pub(super) fn share_immutable_data(
    members: &mut [TokenStream],
    runtime_paths: &[String],
) -> DataSharePlan {
    let mut split: Vec<Vec<Item>> = members.iter().map(split_items).collect();

    let mut groups: FastHashMap<(&str, String), Group> = FastHashMap::default();
    for (member, items) in split.iter().enumerate() {
        collect(
            member,
            &runtime_paths[member],
            items,
            &mut Vec::new(),
            &mut groups,
        );
    }

    // Two byte-identical items cannot share a module -- they have the same
    // name, and one module cannot declare it twice -- so every site of a group
    // is in a module of its own and every one of them can be replaced by an
    // import. A group with two sites therefore emits one item instead of two,
    // whether the second copy is in another member or deeper in the same one.
    let mut shared: Vec<(String, Group)> = groups
        .into_iter()
        .filter(|(_, group)| group.sites.len() >= 2)
        .filter(|(_, group)| group.bytes * (group.sites.len() - 1) >= MIN_SAVING)
        .map(|((_, sort_key), group)| (sort_key, group))
        .collect();
    // `HashMap` iteration order is unspecified, and the generated module names
    // are positional, so sort into a total order that depends only on the
    // items themselves.
    shared.sort_by(|left, right| left.0.cmp(&right.0));

    let mut plan = DataSharePlan {
        modules: Vec::new(),
        shared_items: 0,
        borrowings: 0,
        shared_bytes: 0,
        borrowed: vec![Vec::new(); members.len()],
    };
    if shared.is_empty() {
        return plan;
    }

    // One module per shared item rather than one module holding all of them, so
    // a member imports exactly what it borrows and nothing else: a member that
    // borrows one table does not acquire a path to another member's.
    let mut replacements: FastHashMap<(usize, Vec<usize>), TokenStream> = FastHashMap::default();
    for (number, (_, group)) in shared.iter().enumerate() {
        let module = Ident::new(
            &format!("__regexity_shared_data_{number}"),
            Span::call_site(),
        );
        let item = &group.body;
        let name = &group.name;
        plan.modules.push(quote! {
            mod #module {
                pub #item
            }
        });

        for site in &group.sites {
            let visibility = &site.visibility;
            // The shared modules sit beside the members, so an item relocated
            // out of a submatcher has to climb back out of every module the
            // submatcher nests it in.
            let hops = ascent(site.path.len());
            replacements.insert(
                (site.member, site.path.clone()),
                quote! { #visibility use #hops #module::#name; },
            );
            let borrowed = &mut plan.borrowed[site.member];
            if !borrowed.iter().any(|(item, _)| *item == number) {
                borrowed.push((number, name.to_string()));
            }
        }
        plan.shared_items += 1;
        plan.borrowings += group.sites.len();
        // Every copy after the first is a copy no longer emitted.
        plan.shared_bytes += group.bytes * (group.sites.len() - 1);
    }

    for (member, items) in split.iter_mut().enumerate() {
        if rewrite(member, items, &mut Vec::new(), &replacements) {
            members[member] = items.iter().map(Item::tokens).collect();
        }
    }

    plan
}

/// Walk one module's items, and every module they contain, recording each
/// relocatable item under the path that reaches it.
///
/// The recursion is the point: a matcher that delegates counting or span
/// finding to a submatcher emits that submatcher as a whole nested matcher,
/// tables and all, so its data sits two modules below the member's own. A pass
/// that descended one level would relocate the outer copy of a table and leave
/// the identical inner one where it was.
///
/// `path` is the chain of item indices that reaches `items` from the member's
/// top level, which addresses a site independently of its contents and gives
/// the rewrite a way back to it.
fn collect<'a>(
    member: usize,
    runtime: &'a str,
    items: &[Item],
    path: &mut Vec<usize>,
    groups: &mut FastHashMap<(&'a str, String), Group>,
) {
    // Only the *containing* module's names matter: Rust resolves an unqualified
    // name in the module it is written in, not in that module's ancestors.
    let local: FastHashSet<String> = items.iter().flat_map(Item::names).collect();
    for (index, item) in items.iter().enumerate() {
        path.push(index);
        if let Some(inner) = &item.children {
            collect(member, runtime, inner, path, groups);
        } else if let Some(admitted) = item.shareable(&local) {
            let sort_key = admitted.body.to_string();
            let Candidate {
                name,
                visibility,
                body,
                bytes,
            } = admitted;
            let group = groups.entry((runtime, sort_key)).or_insert_with(|| Group {
                body,
                name,
                bytes,
                sites: Vec::new(),
            });
            group.sites.push(Site {
                member,
                path: path.clone(),
                visibility,
            });
        }
        path.pop();
    }
}

/// Put every replacement this member is owed in place, at whatever depth it
/// was found, and report whether anything moved.
///
/// A module is rebuilt only when something inside it changed, and
/// [`split_items`] reassembles what it split verbatim, so an untouched subtree
/// comes through as the same tokens it went in as.
fn rewrite(
    member: usize,
    items: &mut [Item],
    path: &mut Vec<usize>,
    replacements: &FastHashMap<(usize, Vec<usize>), TokenStream>,
) -> bool {
    let mut changed = false;
    for (index, item) in items.iter_mut().enumerate() {
        path.push(index);
        if let Some(inner) = &mut item.children {
            if rewrite(member, inner, path, replacements) {
                let rebuilt: TokenStream = inner.iter().map(Item::tokens).collect();
                item.replace_module_body(rebuilt);
                changed = true;
            }
        } else if let Some(replacement) = replacements.get(&(member, path.clone())) {
            item.replace_with(replacement.clone());
            changed = true;
        }
        path.pop();
    }
    changed
}

/// The path prefix that reaches the batch module from an item whose own path is
/// `depth` long.
///
/// One `super` per module between the two. An item at the member's own top
/// level is already a child of the batch module and needs `self`, because a
/// `use` beginning with a bare identifier names a crate.
fn ascent(depth: usize) -> TokenStream {
    let hops = depth.saturating_sub(1);
    if hops == 0 {
        return quote! { self:: };
    }
    (0..hops).map(|_| quote! { super:: }).collect()
}

/// A set of byte-identical items, and everywhere they were found.
struct Group {
    /// The item with its visibility stripped, which is what the shared module
    /// re-declares `pub`. Sharing keys on this, so two members spelling the
    /// same table under different visibilities still share one copy.
    body: TokenStream,
    name: Ident,
    bytes: usize,
    sites: Vec<Site>,
}

/// Where one copy of a shared item was found.
struct Site {
    member: usize,
    /// The chain of item indices that reaches this copy from the member's top
    /// level. Its last element addresses the item; its length is how deeply
    /// the item is nested, which is what the replacement `use` has to climb.
    path: Vec<usize>,
    /// The visibility this copy was written with, which its replacement `use`
    /// has to keep so that a `pub static` stays reachable from the matcher's
    /// `impl`.
    visibility: TokenStream,
}

/// One top-level item, as the tokens that spell it.
struct Item {
    tokens: Vec<TokenTree>,
    children: Option<Vec<Self>>,
}

impl Item {
    /// The item as a token stream, unchanged.
    fn tokens(&self) -> TokenStream {
        self.tokens.iter().cloned().collect()
    }

    /// The declared name of an item this pass understands, for the local-name
    /// set that decides whether a sibling may be relocated.
    ///
    /// Deliberately generous: a name missed here is a dependency not seen, so
    /// every shape that declares one is matched, not only the shareable ones.
    fn names(&self) -> Vec<String> {
        let mut tokens = self.significant();
        while let Some(TokenTree::Ident(ident)) = tokens.next() {
            if ident == "pub" {
                // `pub(crate)` and friends: skip the restriction group.
                tokens.next_if_group(Delimiter::Parenthesis);
            } else if ident == "static"
                || ident == "const"
                || ident == "fn"
                || ident == "type"
                || ident == "mod"
                || ident == "struct"
                || ident == "enum"
                || ident == "trait"
                || ident == "union"
            {
                let mut rest = tokens;
                // `static mut` is not shareable, but it still declares a name.
                if let Some(TokenTree::Ident(next)) = rest.peek()
                    && next == "mut"
                {
                    rest.next();
                }
                return match rest.next() {
                    Some(TokenTree::Ident(name)) => vec![name.to_string()],
                    _ => Vec::new(),
                };
            } else if ident == "use" {
                return idents(&tokens.collect::<Vec<_>>()).collect();
            } else {
                return Vec::new();
            }
        }
        Vec::new()
    }

    /// This item's body, if it is `mod NAME { ... }`.
    fn module_body(&self) -> Option<TokenStream> {
        let mut tokens = self.significant();
        let TokenTree::Ident(keyword) = tokens.next()? else {
            return None;
        };
        if keyword != "mod" {
            return None;
        }
        let TokenTree::Ident(_) = tokens.next()? else {
            return None;
        };
        match tokens.next()? {
            TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => {
                Some(group.stream())
            }
            _ => None,
        }
    }

    /// Replace the body of the `mod` this item is, keeping its attributes,
    /// visibility and name exactly as they were.
    fn replace_module_body(&mut self, body: TokenStream) {
        let Some(at) = self.tokens.iter().position(|token| {
            matches!(token, TokenTree::Group(group) if group.delimiter() == Delimiter::Brace)
        }) else {
            return;
        };
        let group = proc_macro2::Group::new(Delimiter::Brace, body);
        self.tokens[at] = TokenTree::Group(group);
    }

    /// Become `replacement` instead of what was written.
    fn replace_with(&mut self, replacement: TokenStream) {
        self.tokens = replacement.into_iter().collect();
        self.children = None;
    }

    /// The item's tokens with leading `#[...]` attributes skipped.
    fn significant(&self) -> Cursor<'_> {
        let mut at = 0;
        while at + 1 < self.tokens.len() {
            let TokenTree::Punct(punct) = &self.tokens[at] else {
                break;
            };
            if punct.as_char() != '#' {
                break;
            }
            match &self.tokens[at + 1] {
                TokenTree::Group(group) if group.delimiter() == Delimiter::Bracket => at += 2,
                _ => break,
            }
        }
        Cursor {
            tokens: &self.tokens,
            at,
        }
    }

    /// Whether this item is immutable data that may be relocated, and what it
    /// is worth, given the names its module already declares.
    fn shareable(&self, local: &FastHashSet<String>) -> Option<Candidate> {
        let mut tokens = self.significant();
        let mut visibility = Vec::new();
        let keyword = loop {
            match tokens.next()? {
                TokenTree::Ident(ident) if ident == "pub" => {
                    visibility.push(TokenTree::Ident(ident));
                    if let Some(group) = tokens.next_if_group(Delimiter::Parenthesis) {
                        visibility.push(group);
                    }
                }
                TokenTree::Ident(ident) => break ident,
                _ => return None,
            }
        };
        // `static` has storage; `const` does not, so relocating one would move
        // tokens and remove no bytes.
        if keyword != "static" {
            return None;
        }
        let name = match tokens.next()? {
            // `static mut` is neither immutable nor sound to alias.
            TokenTree::Ident(ident) if ident == "mut" => return None,
            TokenTree::Ident(ident) => ident,
            _ => return None,
        };
        match tokens.next()? {
            TokenTree::Punct(punct) if punct.as_char() == ':' => {}
            _ => return None,
        }

        let mut ty = Vec::new();
        let mut init = Vec::new();
        let mut in_type = true;
        for token in tokens {
            if in_type
                && let TokenTree::Punct(punct) = &token
                && punct.as_char() == '='
            {
                in_type = false;
                continue;
            }
            if in_type {
                ty.push(token);
            } else {
                init.push(token);
            }
        }
        if in_type || init.is_empty() {
            return None;
        }
        // Drop the terminating `;`.
        match init.last() {
            Some(TokenTree::Punct(punct)) if punct.as_char() == ';' => {
                init.pop();
            }
            _ => return None,
        }

        // The type decides immutability. Every lazily-built engine this compiler
        // emits is a `OnceLock<..>`, and no interior-mutable type is spellable
        // from primitives, so the allowlist is what rejects them.
        if !idents(&ty).all(|ident| {
            PRIMITIVE_TYPES.contains(&ident.as_str()) || PRIMITIVE_PATHS.contains(&ident.as_str())
        }) {
            return None;
        }
        // The one thing a module elsewhere cannot resolve is a name that lived
        // beside the original -- or a path written relative to where the
        // original sat, which relocating would silently re-aim. Absolute paths
        // and the item's own name are all that survive the move, so anything
        // else disqualifies it.
        let own = name.to_string();
        if idents(&ty).chain(idents(&init)).any(|ident| {
            matches!(ident.as_str(), "super" | "crate" | "self" | "Self")
                || (ident != own && local.contains(&ident))
        }) {
            return None;
        }

        Some(Candidate {
            bytes: estimated_bytes(&ty, &init),
            body: self.significant().skip(visibility.len()).collect(),
            name,
            visibility: visibility.into_iter().collect(),
        })
    }
}

/// Every identifier appearing anywhere in `tokens`, including inside groups.
fn idents(tokens: &[TokenTree]) -> impl Iterator<Item = String> {
    let mut out = Vec::new();
    let mut stack: Vec<TokenTree> = tokens.iter().rev().cloned().collect();
    while let Some(token) = stack.pop() {
        match token {
            TokenTree::Ident(ident) => out.push(ident.to_string()),
            TokenTree::Group(group) => stack.extend(group.stream()),
            _ => {}
        }
    }
    out.into_iter()
}

/// How many bytes of `static` storage `ty` describes.
///
/// Only shapes whose size follows from the type are counted: a fixed-size array
/// of a primitive, and a reference to a slice literal whose element count is
/// visible in the initializer. Anything else is reported as a shared item
/// carrying no byte claim, because a number that cannot be derived is worse
/// than no number.
fn estimated_bytes(ty: &[TokenTree], init: &[TokenTree]) -> usize {
    if let Some(TokenTree::Group(group)) = ty.first()
        && group.delimiter() == Delimiter::Bracket
    {
        let inner: Vec<TokenTree> = group.stream().into_iter().collect();
        let mut parts =
            inner.split(|token| matches!(token, TokenTree::Punct(punct) if punct.as_char() == ';'));
        let element = parts.next().unwrap_or_default();
        if let Some(length) = parts.next()
            && let Some(size) = primitive_size(element)
            && let [TokenTree::Literal(literal)] = length
            && let Ok(count) = literal.to_string().replace('_', "").parse::<usize>()
        {
            return count.saturating_mul(size);
        }
        return 0;
    }
    // `&[T]`: a fat pointer plus the promoted array the initializer spells out.
    if let Some(TokenTree::Punct(punct)) = ty.first()
        && punct.as_char() == '&'
        && let Some(TokenTree::Group(group)) = ty.get(1)
        && group.delimiter() == Delimiter::Bracket
    {
        let element: Vec<TokenTree> = group.stream().into_iter().collect();
        let size = primitive_size(&element).unwrap_or(WIDE_REFERENCE);
        return WIDE_REFERENCE.saturating_add(elements(init).saturating_mul(size));
    }
    0
}

/// A reference to unsized data, which is a pointer and a length.
const WIDE_REFERENCE: usize = 16;

/// The size of a primitive type spelled by `tokens`, if it is one.
///
/// A reference is counted as a wide one because every reference this compiler
/// emits into a `static` is to `str` or to a slice.
fn primitive_size(tokens: &[TokenTree]) -> Option<usize> {
    if let Some(TokenTree::Punct(punct)) = tokens.first()
        && punct.as_char() == '&'
    {
        return Some(WIDE_REFERENCE);
    }
    let [TokenTree::Ident(ident)] = tokens else {
        // `::core::option::Option<&str>` and the like: a niche-optimized option
        // of a wide reference is the width of the reference.
        let names: Vec<String> = idents(tokens).collect();
        if names.iter().any(|name| name == "Option")
            && tokens
                .iter()
                .any(|token| matches!(token, TokenTree::Punct(punct) if punct.as_char() == '&'))
        {
            return Some(WIDE_REFERENCE);
        }
        return None;
    };
    match ident.to_string().as_str() {
        "bool" | "i8" | "u8" => Some(1),
        "i16" | "u16" => Some(2),
        "char" | "f32" | "i32" | "u32" => Some(4),
        "f64" | "i64" | "isize" | "u64" | "usize" => Some(8),
        "i128" | "u128" => Some(16),
        _ => None,
    }
}

/// How many elements the outermost array literal of `init` holds.
fn elements(init: &[TokenTree]) -> usize {
    let Some(TokenTree::Group(group)) = init.iter().find(
        |token| matches!(token, TokenTree::Group(group) if group.delimiter() == Delimiter::Bracket),
    ) else {
        return 0;
    };
    let inner: Vec<TokenTree> = group.stream().into_iter().collect();
    if inner.is_empty() {
        return 0;
    }
    inner
        .iter()
        .filter(|token| matches!(token, TokenTree::Punct(punct) if punct.as_char() == ','))
        .count()
        + 1
}

/// A rewindable view over an item's tokens.
struct Cursor<'a> {
    tokens: &'a [TokenTree],
    at: usize,
}

impl Cursor<'_> {
    fn peek(&self) -> Option<&TokenTree> {
        self.tokens.get(self.at)
    }

    /// Take the next token if it is a group with `delimiter`.
    fn next_if_group(&mut self, delimiter: Delimiter) -> Option<TokenTree> {
        match self.tokens.get(self.at) {
            Some(TokenTree::Group(group)) if group.delimiter() == delimiter => {
                self.at += 1;
                self.tokens.get(self.at - 1).cloned()
            }
            _ => None,
        }
    }
}

impl Iterator for Cursor<'_> {
    type Item = TokenTree;

    fn next(&mut self) -> Option<TokenTree> {
        let token = self.tokens.get(self.at)?.clone();
        self.at += 1;
        Some(token)
    }
}

/// Split `tokens` into top-level items.
///
/// Reassembling the result concatenates back to the input exactly, so a shape
/// this does not understand is carried through untouched rather than mangled;
/// only an item that then matches the shareable pattern is ever rewritten.
fn split_items(tokens: &TokenStream) -> Vec<Item> {
    split_items_with_children(tokens, true)
}

fn split_items_with_children(tokens: &TokenStream, descend: bool) -> Vec<Item> {
    let mut items = Vec::new();
    let mut current: Vec<TokenTree> = Vec::new();
    let mut after_attribute = true;
    for token in tokens.clone() {
        let ends = match &token {
            // A `;` ends `static`, `const`, `use`, `type` and a macro call.
            TokenTree::Punct(punct) if punct.as_char() == ';' => true,
            // A braced body ends `fn`, `mod`, `impl` and friends -- but not a
            // struct literal in an initializer, which is why the keyword has to
            // be there too.
            TokenTree::Group(group)
                if group.delimiter() == Delimiter::Brace
                    && !after_attribute
                    && current.iter().any(|token| {
                        matches!(token, TokenTree::Ident(ident)
                        if matches!(
                            ident.to_string().as_str(),
                            "fn" | "mod" | "impl" | "struct" | "enum" | "trait" | "union"
                        ))
                    }) =>
            {
                true
            }
            _ => false,
        };
        // An attribute is `#` then a bracketed group; the group must not be
        // mistaken for the start of an item body.
        after_attribute = match &token {
            TokenTree::Punct(punct) if punct.as_char() == '#' => true,
            TokenTree::Group(group) if group.delimiter() == Delimiter::Bracket => after_attribute,
            _ => false,
        };
        current.push(token);
        if ends {
            items.push(item_from_tokens(mem::take(&mut current), descend));
        }
    }
    if !current.is_empty() {
        items.push(item_from_tokens(current, descend));
    }
    items
}

fn item_from_tokens(tokens: Vec<TokenTree>, descend: bool) -> Item {
    let mut item = Item {
        tokens,
        children: None,
    };
    if descend {
        item.children = item.module_body().map(|body| split_items(&body));
    }
    item
}

pub(super) fn promote_member_exports(
    tokens: &TokenStream,
    type_name: &str,
    push: bool,
) -> TokenStream {
    let pusher = format!("__RegexityPusher{type_name}");
    split_items_with_children(tokens, false)
        .into_iter()
        .map(|mut item| {
            let mut cursor = item.significant();
            let start = cursor.at;
            if matches!(cursor.peek(), Some(TokenTree::Ident(ident)) if ident == "pub") {
                cursor.next();
                cursor.next_if_group(Delimiter::Parenthesis);
            }
            let keyword_at = cursor.at;
            if matches!(cursor.next(), Some(TokenTree::Ident(ident)) if ident == "struct")
                && matches!(cursor.next(), Some(TokenTree::Ident(ident))
                    if ident == type_name || (push && ident == pusher))
            {
                item.tokens.splice(start..keyword_at, quote! { pub });
            }
            item.tokens()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use quote::quote;

    use super::*;

    #[test]
    fn export_promotion_preserves_attributes_helpers_and_restricted_visibility() {
        let original = quote! {
            #[derive(Clone)]
            pub(in crate::outer) struct Matcher;
            #[doc(hidden)]
            pub(in crate::outer) struct __RegexityPusherMatcher(u8);
            struct Private;
            mod helper { struct Matcher; }
        };
        let promoted = promote_member_exports(&original, "Matcher", true);
        assert_eq!(
            promoted.to_string(),
            quote! {
                #[derive(Clone)]
                pub struct Matcher;
                #[doc(hidden)]
                pub struct __RegexityPusherMatcher(u8);
                struct Private;
                mod helper { struct Matcher; }
            }
            .to_string(),
        );
    }

    #[test]
    fn cached_decomposition_keeps_unmodified_subtrees_and_sorted_artifacts() {
        let member = quote! {
            mod matcher {
                static Z: [u8; 128] = [0; 128];
                mod helper { static A: [u8; 128] = [1; 128]; }
                mod untouched { fn value() -> u8 { 42 } }
            }
        };
        let mut members = vec![member.clone(), member];
        let plan = share_immutable_data(&mut members, &["runtime".into(), "runtime".into()]);
        assert_eq!(plan.shared_items, 2);
        assert!(plan.modules[0].to_string().contains("static A"));
        assert!(plan.modules[1].to_string().contains("static Z"));
        let untouched = quote! { mod untouched { fn value() -> u8 { 42 } } }.to_string();
        for member in members {
            assert!(member.to_string().contains(&untouched));
        }
    }

    #[test]
    fn nested_duplicate_data_is_relocated_with_the_correct_ascent() {
        let member = quote! {
            mod matcher {
                static MEMBER: [u8; 256] = [0; 256];
                mod helper {
                    static MEMBER: [u8; 256] = [0; 256];
                }
            }
        };
        let mut members = vec![member.clone(), member];
        let plan = share_immutable_data(&mut members, &["runtime".into(), "runtime".into()]);
        let generated = members
            .iter()
            .chain(plan.modules.iter())
            .map(TokenStream::to_string)
            .collect::<String>();

        assert_eq!(plan.shared_items, 1);
        assert_eq!(plan.borrowings, 4);
        assert_eq!(plan.shared_bytes, 256 * 3);
        assert_eq!(generated.matches("static MEMBER").count(), 1);
        assert_eq!(
            generated
                .matches("__regexity_shared_data_0 :: MEMBER")
                .count(),
            4
        );
        assert!(generated.contains("use super :: super :: __regexity_shared_data_0 :: MEMBER"));
    }
}
