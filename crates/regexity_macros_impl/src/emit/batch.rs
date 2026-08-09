//! Lowering several independent matchers together.
//!
//! # What a batch is for
//!
//! Compiling each expression as an island means two matchers that selected the
//! same table, the same class or the same kernel each carry their own copy, and
//! neither `rustc` nor LLVM can be relied on to merge them: the constants differ in
//! ways that defeat identical-code folding, and the decision is made after the
//! point where it could still be made cheaply. A batch has every selected plan
//! in hand before the first one becomes tokens, so it can decide deliberately.
//!
//! # What it deliberately is not
//!
//! Nothing here changes what any member *does*. There is no combined scan, no
//! shared cursor, no shared scratch and no change to match order, captures,
//! empty-match advancement or push ownership: each member remains the matcher a
//! lone `regex!` would have produced, usable without ever naming its siblings.
//! The only thing that moves is where an immutable, byte-identical artifact
//! lives.
//!
//! # What is shared, and what is refused
//!
//! Only artifacts whose *emitted bytes* are identical are shared, keyed on the
//! artifact's own contents rather than on anything named after a member. Two
//! classes qualify, and they are found in two different ways because they are
//! knowable at two different times:
//!
//! * **DFA transition tables**, decided from the plan. Two members holding the
//!   same [`CompiledDfa`] emit the same tables, and that is settled before a
//!   token exists, so the tables are never emitted twice in the first place.
//!   They are also the largest thing this compiler emits.
//! * **Every other immutable `static`** -- class membership tables, terminal
//!   byte tables, needle arrays, capture-name lists -- decided from the tokens,
//!   because that is the first moment they exist. [`super::share`] does the
//!   finding; the rule it applies is that a `static` built from primitive types
//!   and naming none of its module's other items resolves identically from a
//!   sibling module, so relocating it cannot change what it means.
//!
//! Four candidate classes are *refused*, and it is worth saying why rather than
//! quietly not doing them:
//!
//! * **Lazily-built engines** -- `Substring`, `CiSubstring`, `LiteralSet`,
//!   `FoldedBoundaryLiteralSet`, `Prefilter`, `RangeScanner`, and the Teddy
//!   automata inside them -- are held in `OnceLock`s. They are the most
//!   tempting class, because two members with the same literals build the same
//!   engine and each pays a heap allocation for it. They are refused because a
//!   `OnceLock` is not immutable data: it is state that the first caller
//!   initializes. Sharing one makes a member's first call able to *block* on an
//!   unrelated member's initialization, and moves where an allocation failure
//!   during that initialization is attributed. That is a run-time coupling
//!   between matchers that are documented to have none, so the saving is not
//!   taken. The primitive-type rule in [`super::share`] is what enforces it.
//! * **`const` items** -- `NCAPS`, `MIN_LEN`, `PATTERN` and their neighbours --
//!   have no storage. A `const` is substituted at each use, so relocating one
//!   would add a `use` to the generated source and remove no bytes from the
//!   object file.
//! * **`static`s emitted inside a function body** -- the needle arrays and
//!   ASCII tables that some count kernels build -- are not top-level items and
//!   are not addressable from another module. Hoisting one means rewriting a
//!   generated function body, which is a code transformation and not a
//!   relocation; this pass does not do those.
//! * **Unicode property and general-category tables** are not emitted at all.
//!   They live in the runtime crate, and generated code calls into them, so
//!   every matcher in every batch already shares one copy. There is nothing
//!   here to deduplicate.
//!
//! A member that turns out not to emit its tables at all -- an earlier strategy
//! won -- is not counted, and a shared copy with fewer than two users is not
//! worth the module it would live in, so the batch falls back to the ordinary
//! flat layout rather than paying for a saving it did not make.
//!
//! # The budget is a report, not a lever
//!
//! [`BatchCodegenFacts::budget`] states what the batch is estimated to cost and
//! what the sharing took off that. It deliberately does not feed back into plan
//! selection: choosing a different strategy because a batch looked large would
//! be a guess about `.text` made from a structural estimate, and P6's own
//! contract is that batching changes no member's plan. The budget exists so
//! that a measurement (B6) can be joined to it, not so that codegen can act on
//! it unmeasured.

use crate::fast_hash::FastHashMap;
use core::cell::Cell;

use proc_macro2::{Ident, Span, TokenStream};
use quote::{format_ident, quote};

use crate::ast::Node;
use crate::dfa::CompiledDfa;

use super::CodegenFacts;
use super::dfa::{DfaTableSource, dfa_table_bytes, emit_dfa_table_defs};
use super::generated_attr::generated_code_attr;
use super::plan::PlanSizeEstimate;
use super::regex::{EmitContext, emit_regex_reporting, emit_regex_reporting_with};
use super::share::{promote_member_exports, share_immutable_data};
use std::collections::hash_map::Entry;

/// One analyzed member of a batch, ready to lower.
pub(crate) struct BatchMember {
    /// Everything the emitter needs for this member alone.
    pub(crate) ctx: EmitContext,
    /// The reduced tree the emitter walks.
    pub(crate) root: Node,
}

/// What the emitter decided for one member of a batch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatchMemberFacts {
    /// The name of the generated matcher type.
    pub type_name: String,
    /// The member's own codegen decisions, identical to what compiling it
    /// alone would have reported.
    pub facts: CodegenFacts,
    /// Which shared artifact this member borrows, if any. The index is into the
    /// batch's own artifact numbering and is stable only within one batch.
    pub shared_artifact: Option<usize>,
    /// The immutable data items this member imports instead of emitting: the
    /// artifact index, and the name it is imported under. Sorted by index.
    ///
    /// Names are the emitter's own -- `CAPTURE_NAMES`, `MEMBER`, `TERMINAL` --
    /// so a test can assert *which* artifact was shared and not merely that
    /// something was.
    pub shared_data: Vec<(usize, String)>,
}

/// What the batch decided, on top of what each member decided.
///
/// Everything here is a *decision*, never a behaviour: two batches differing in
/// any of these fields answer every haystack identically, member for member,
/// and identically to compiling each member on its own. That is what makes the
/// record worth asserting, and it is the only way a test can tell that sharing
/// happened at all.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatchCodegenFacts {
    /// One entry per member, in declaration order.
    pub members: Vec<BatchMemberFacts>,
    /// How many artifacts are emitted once and used by more than one member.
    pub shared_artifacts: usize,
    /// How many members borrow one of those artifacts.
    pub sharing_members: usize,
    /// The `static` bytes the sharing removed: for each shared artifact, its
    /// size times the number of copies that are no longer emitted.
    ///
    /// An estimate of the generated *data*, not of the object file: it counts
    /// the arrays the generated code holds rather than the byte-string literals
    /// they are decoded from, and says nothing about what the linker would have
    /// merged anyway.
    pub shared_bytes: usize,
    /// What the batch is estimated to cost, and what sharing took off it.
    pub budget: BatchSizeBudget,
}

/// The batch's structural footprint estimate, before and after sharing.
///
/// A report, not a lever. Nothing in codegen reads it: choosing a different
/// plan because a batch looked large would be acting on a structural estimate
/// as though it were a `.text` measurement, and P6's contract is that batching
/// changes no member's plan. The estimate is published so that a measurement
/// can be joined to it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BatchSizeBudget {
    /// Every member's [`PlanSizeEstimate`] added up, with no deduction: what
    /// the same declarations compiled one at a time would have cost.
    pub members: PlanSizeEstimate,
    /// The same total with `descriptor_bytes` reduced by what sharing removed.
    ///
    /// Only that field moves. Both sharing passes relocate data and neither
    /// rewrites a function body, so the function and generated-unit counts are
    /// the same in a batch as they are apart.
    pub net: PlanSizeEstimate,
    /// The estimated data bytes no longer emitted, from both sharing passes.
    pub deduplicated_bytes: u32,
    /// How many top-level items are no longer emitted, counting every copy
    /// after the first of each shared artifact.
    pub deduplicated_items: u32,
}

impl BatchCodegenFacts {
    /// The facts for the member generating `type_name`.
    #[must_use]
    pub fn member(&self, type_name: &str) -> Option<&BatchMemberFacts> {
        self.members.iter().find(|m| m.type_name == type_name)
    }
}

/// Lower every member, sharing what can be shared.
///
/// Lower declarations with their original visibility, then promote the facade's
/// exported types only if immutable sharing survives.
pub(crate) fn emit_regex_batch(members: Vec<BatchMember>) -> (TokenStream, BatchCodegenFacts) {
    // One member shares nothing with itself, and lowering it against its own
    // visibility is what makes a batch of one the same tokens as the
    // declaration standing alone rather than merely the same behaviour.
    if members.len() < 2 {
        let (bodies, member_facts): (Vec<TokenStream>, Vec<CodegenFacts>) =
            lower(&members, &[None], &[], &[]).into_iter().unzip();
        return flat(&members, bodies, member_facts);
    }

    // The facade: a shared artifact needs a module both borrowers can name, and
    // the only such module that also works when `regexes!` is invoked inside a
    // function body is one that *contains* them -- `super::` in a `mod` declared
    // in a block resolves to the enclosing module, not to the block. So the
    // members move inside one batch module and are re-exported under the
    // visibility each of them asked for.
    //
    // Keep the original declarations while discovering sharing. Only a batch
    // that actually shares data needs its exported types promoted to public.
    let original_visibility: Vec<TokenStream> =
        members.iter().map(|m| m.ctx.visibility.clone()).collect();
    let (group_of, group_count) = plan_sharing(&members);
    let shared_idents: Vec<Ident> = (0..group_count).map(shared_module_ident).collect();
    let borrowed: Vec<Cell<bool>> = members.iter().map(|_| Cell::new(false)).collect();
    let mut lowered = lower(&members, &group_of, &shared_idents, &borrowed);

    // A group whose members all took some other strategy borrowed nothing, and
    // a group with one borrower saves nothing, so its member goes back to
    // emitting the tables itself. Doing that before the token pass runs lets
    // the token pass see those tables and decide about them on its own terms.
    let users = borrowers(&group_of, &borrowed, group_count);
    for (i, member) in members.iter().enumerate() {
        if borrowed[i].get() && users[group_of[i].unwrap_or_default()] < 2 {
            lowered[i] = emit_regex_reporting(&member.root, &member.ctx);
            borrowed[i].set(false);
        }
    }

    let runtime_paths: Vec<String> = members
        .iter()
        .map(|m| m.ctx.runtime_path.to_string())
        .collect();
    let mut bodies = Vec::with_capacity(lowered.len());
    let mut raw_facts = Vec::with_capacity(lowered.len());
    for (tokens, member_facts) in lowered {
        bodies.push(tokens);
        raw_facts.push(member_facts);
    }
    let data = share_immutable_data(&mut bodies, &runtime_paths);

    if users.iter().all(|&n| n < 2) && data.is_empty() {
        return flat(&members, bodies, raw_facts);
    }

    for (body, member) in bodies.iter_mut().zip(&members) {
        *body = promote_member_exports(body, &member.ctx.type_name, member.ctx.push.is_some());
    }

    let attr = generated_code_attr();
    let mut shared_modules = Vec::new();
    let mut artifact_number = vec![None; group_count];
    let mut shared_artifacts = 0;
    let mut shared_bytes = 0;
    let mut deduplicated_items = 0_u32;
    for (group, &count) in users.iter().enumerate() {
        if count < 2 {
            continue;
        }
        let owner = group_of
            .iter()
            .position(|g| *g == Some(group))
            .expect("a group exists because a member is in it");
        let dfa = members[owner]
            .ctx
            .dfa
            .as_deref()
            .expect("only a member with tables is grouped");
        let ident = &shared_idents[group];
        let defs = emit_dfa_table_defs(
            dfa,
            &members[owner].ctx.runtime_path,
            &quote! { pub(super) },
        );
        shared_modules.push(quote! {
            #attr
            mod #ident {
                #defs
            }
        });
        artifact_number[group] = Some(shared_artifacts);
        shared_artifacts += 1;
        shared_bytes += dfa_table_bytes(dfa) * (count - 1);
        deduplicated_items += DFA_TABLE_ITEMS * u32::try_from(count - 1).unwrap_or(u32::MAX);
    }

    // The token pass numbers its own modules from zero, so its artifacts
    // continue the plan pass's numbering rather than collide with it.
    let data_first = shared_artifacts;
    shared_artifacts += data.shared_items;
    shared_bytes += data.shared_bytes;
    deduplicated_items +=
        u32::try_from(data.borrowings.saturating_sub(data.shared_items)).unwrap_or(u32::MAX);

    let member_facts: Vec<BatchMemberFacts> = members
        .iter()
        .zip(raw_facts)
        .enumerate()
        .map(|(i, (member, member_facts))| BatchMemberFacts {
            type_name: member.ctx.type_name.clone(),
            facts: member_facts,
            shared_artifact: borrowed[i]
                .get()
                .then(|| group_of[i].and_then(|group| artifact_number[group]))
                .flatten(),
            shared_data: data.borrowed[i]
                .iter()
                .map(|(item, name)| (data_first + item, name.clone()))
                .collect(),
        })
        .collect();
    // A member counts once however many artifacts it borrows.
    let sharing_members = member_facts
        .iter()
        .filter(|member| member.shared_artifact.is_some() || !member.shared_data.is_empty())
        .count();
    let facts = BatchCodegenFacts {
        budget: budget(&member_facts, shared_bytes, deduplicated_items),
        members: member_facts,
        shared_artifacts,
        sharing_members,
        shared_bytes,
    };

    let batch = batch_module_ident(&members);
    let data_modules = &data.modules;
    let exports = members
        .iter()
        .zip(&original_visibility)
        .map(|(member, visibility)| export(&batch, member, visibility, &attr));
    let tokens = quote! {
        #attr
        mod #batch {
            // The members' own attributes were written where the invocation
            // was, so the names they reach for have to still resolve one module
            // deeper than the caller wrote them.
            #attr
            use super::*;

            #( #shared_modules )*
            #( #data_modules )*
            #( #bodies )*
        }

        #( #exports )*
    };
    (tokens, facts)
}

/// How many top-level items one shared DFA table module holds.
///
/// The terminator, and per direction a class map, a transition table, an
/// end-of-input row and a start-state row. A member that borrows the module
/// emits none of them, which is what the item count in the budget records.
const DFA_TABLE_ITEMS: u32 = 9;

/// Lower every member once, against the table source its group calls for.
fn lower(
    members: &[BatchMember],
    group_of: &[Option<usize>],
    shared_idents: &[Ident],
    borrowed: &[Cell<bool>],
) -> Vec<(TokenStream, CodegenFacts)> {
    members
        .iter()
        .enumerate()
        .map(|(i, member)| match group_of.get(i).copied().flatten() {
            Some(group) => emit_regex_reporting_with(
                &member.root,
                &member.ctx,
                &DfaTableSource::Shared {
                    module: &shared_idents[group],
                    used: &borrowed[i],
                },
            ),
            None => emit_regex_reporting(&member.root, &member.ctx),
        })
        .collect()
}

/// How many members actually emitted a borrow of each shared table module.
///
/// A group whose members all took some other strategy borrowed nothing, and a
/// group with one borrower saves nothing, so the count is what decides whether
/// the module is worth existing.
fn borrowers(group_of: &[Option<usize>], borrowed: &[Cell<bool>], groups: usize) -> Vec<usize> {
    let mut users = vec![0_usize; groups];
    for (i, cell) in borrowed.iter().enumerate() {
        if cell.get() {
            users[group_of[i].expect("only a grouped member is offered a shared table")] += 1;
        }
    }
    users
}

/// Sum the members' own footprint estimates and subtract what sharing removed.
///
/// The deduction lands on `descriptor_bytes` alone, and that is not a
/// simplification: both passes relocate *data* and neither rewrites a function
/// body, so the number of emitted functions and of generated code units is the
/// same in a batch as it is in the same members compiled apart. Claiming a
/// saving there would be claiming one that was refused.
fn budget(
    facts: &[BatchMemberFacts],
    shared_bytes: usize,
    deduplicated_items: u32,
) -> BatchSizeBudget {
    let members = facts
        .iter()
        .map(|member| member.facts.plans.size_estimate())
        .fold(PlanSizeEstimate::default(), |total, member| {
            PlanSizeEstimate {
                emitted_functions: total
                    .emitted_functions
                    .saturating_add(member.emitted_functions),
                generated_units: total.generated_units.saturating_add(member.generated_units),
                descriptor_bytes: total
                    .descriptor_bytes
                    .saturating_add(member.descriptor_bytes),
            }
        });
    let deduplicated_bytes = u32::try_from(shared_bytes).unwrap_or(u32::MAX);
    BatchSizeBudget {
        members,
        net: PlanSizeEstimate {
            descriptor_bytes: members.descriptor_bytes.saturating_sub(deduplicated_bytes),
            ..members
        },
        deduplicated_bytes,
        deduplicated_items,
    }
}

/// Re-export one member's public names at the invocation site.
///
/// The matcher type and, when the member was built with `push`, the companion
/// pusher -- which appears in the member's `Pushable` impl and so has to be as
/// reachable as the matcher itself.
fn export(
    batch: &Ident,
    member: &BatchMember,
    visibility: &TokenStream,
    attr: &TokenStream,
) -> TokenStream {
    let type_ident = Ident::new(&member.ctx.type_name, Span::call_site());
    let pusher = member.ctx.push.is_some().then(|| {
        let pusher = format_ident!("__RegexityPusher{}", type_ident);
        quote! {
            #attr
            #visibility use #batch::#pusher;
        }
    });
    quote! {
        #attr
        #visibility use #batch::#type_ident;

        #pusher
    }
}

/// Emit every member on its own, exactly as a separate `regex!` would.
///
/// This is what a batch with nothing to share emits, which is what makes a
/// one-member batch and a lone declaration the same tokens rather than merely
/// the same behaviour.
fn flat(
    members: &[BatchMember],
    bodies: Vec<TokenStream>,
    raw_facts: Vec<CodegenFacts>,
) -> (TokenStream, BatchCodegenFacts) {
    let mut tokens = TokenStream::new();
    let mut facts = Vec::with_capacity(members.len());
    for ((member, member_tokens), member_facts) in members.iter().zip(bodies).zip(raw_facts) {
        tokens.extend(member_tokens);
        facts.push(BatchMemberFacts {
            type_name: member.ctx.type_name.clone(),
            facts: member_facts,
            shared_artifact: None,
            shared_data: Vec::new(),
        });
    }
    (
        tokens,
        BatchCodegenFacts {
            budget: budget(&facts, 0, 0),
            members: facts,
            shared_artifacts: 0,
            sharing_members: 0,
            shared_bytes: 0,
        },
    )
}

/// Which members hold byte-identical DFA tables.
///
/// Returns the group each member belongs to (`None` for a member holding no
/// tables, or holding a set nobody else has) and how many groups there are.
///
/// The key is the artifact itself -- both directions' class map, transitions,
/// end-of-input flags and start states, plus the terminator, the quit flag and
/// the runtime path the tables are decoded through. Nothing in it is derived
/// from a type name, a module name or a declaration order, so two members share
/// exactly when the bytes they would emit are the same bytes.
fn plan_sharing(members: &[BatchMember]) -> (Vec<Option<usize>>, usize) {
    let runtime_paths: Vec<String> = members
        .iter()
        .map(|member| member.ctx.runtime_path.to_string())
        .collect();
    let mut first_seen: FastHashMap<(&str, &CompiledDfa), usize> = FastHashMap::default();
    let mut group_of = vec![None; members.len()];
    let mut group_count = 0;
    for (i, member) in members.iter().enumerate() {
        let Some(dfa) = member.ctx.dfa.as_deref() else {
            continue;
        };
        let key = (runtime_paths[i].as_str(), dfa);
        let first = match first_seen.entry(key) {
            Entry::Occupied(entry) => *entry.get(),
            Entry::Vacant(entry) => {
                entry.insert(i);
                continue;
            }
        };
        let group = group_of[first].unwrap_or_else(|| {
            group_count += 1;
            group_count - 1
        });
        group_of[first] = Some(group);
        group_of[i] = Some(group);
    }
    (group_of, group_count)
}

/// The module holding one shared artifact, named by its position in the batch.
fn shared_module_ident(group: usize) -> Ident {
    Ident::new(&format!("__regexity_shared_dfa_{group}"), Span::call_site())
}

/// The module holding a batch's members.
///
/// Named from the members' type names so two batches in one scope do not
/// collide, and so the name is a function of the declaration rather than of
/// compilation order.
fn batch_module_ident(members: &[BatchMember]) -> Ident {
    // FNV-1a, written out rather than taken from `DefaultHasher`, so the name a
    // given declaration produces is fixed by this file and not by a library
    // whose hash is explicitly allowed to change.
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut hash = OFFSET;
    for member in members {
        for byte in member.ctx.type_name.bytes().chain(*b"\0") {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(PRIME);
        }
    }
    Ident::new(&format!("__regexity_batch_{hash:016x}"), Span::call_site())
}
