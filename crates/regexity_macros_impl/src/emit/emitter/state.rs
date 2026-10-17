//! The emitter's state: what it has emitted so far, and the dispatch that
//! drives every other section.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::ptr;

use proc_macro2::{Ident, Literal, Span, TokenStream};
use quote::{ToTokens, quote};

use crate::ast::Node;
use crate::char_class::CharClass;
use crate::dialect::UnsetBackref;
pub(in crate::emit) use crate::dir::Dir;
use crate::emit::tuning::MAX_EMIT_FUNCS;

pub(in crate::emit) struct Emitter {
    pub(in crate::emit) counter: usize,
    pub(in crate::emit) funcs: Vec<TokenStream>,
    /// How many alternations were dispatched through a first-byte switch.
    ///
    /// Recorded because the switch is invisible in a match result: it changes
    /// which branches are *tried*, never which one wins, so a test can only
    /// pin it by asking the emitter what it did.
    pub(in crate::emit) alternation_switches: usize,
    pub(in crate::emit) rt: TokenStream,
    pub(in crate::emit) dir: Dir,
    /// The concrete capture/scratch layout owned by this lowering.
    pub(in crate::emit) capture_layout: CaptureLayout,
    /// The byte that terminates a line for `^`/`$` (default `\n`).
    pub(in crate::emit) line_terminator: u8,
    /// What a backreference to a non-participating group does.
    pub(in crate::emit) unset_backref: UnsetBackref,
    /// Whether conditionals require a completed capture, as in Python.
    pub(in crate::emit) completed_capture_conditionals: bool,
    /// Lexically open captures and their lazily allocated prior-completion slots.
    pub(in crate::emit) open_conditional_captures: HashMap<u32, Option<CaptureSlot>>,
    /// Whether nullable unbounded loops use Rust's capture-preserving priority.
    pub(in crate::emit) preserve_consuming_captures: bool,
    /// Whether the matcher reads a `[u8]` haystack one byte at a time rather
    /// than decoding UTF-8 characters.
    pub(in crate::emit) bytes: bool,
    /// Whether this matcher threads a failure-memoization table.
    ///
    /// When set, the generated functions take `&mut Ctx` (capture slots plus the
    /// memo) in place of `&mut Caps`. Keeping the *parameter* called `caps` and
    /// giving `Ctx` the indexing impls means every `caps[slot]` and every
    /// `f(bytes, caps, pos)` in this file is written once and works either way.
    pub(in crate::emit) memo: bool,
    /// Whether this matcher carries a hard execution budget.
    pub(in crate::emit) budget: bool,
    /// Whether generated CPS calls are suspended at subroutine boundaries and
    /// resumed by the heap-backed trampoline.
    pub(in crate::emit) trampoline: bool,
    /// Number of memo points handed out so far; sizes the runtime table.
    pub(in crate::emit) memo_points: usize,
    /// The loops whose continuation is a memo point, by address.
    pub(in crate::emit) memo_nodes: HashSet<*const Node>,
    /// The nodes whose memo point would be unsound because a capture slot is
    /// still live there, by address; see `collect_memo_unsound`.
    ///
    /// Empty for a pattern without backreferences, which is the whole reason a
    /// point is *allowed* by default and vetoed by name rather than the reverse.
    pub(in crate::emit) memo_unsound: HashSet<*const Node>,
    /// Whether the node currently being emitted is one of [`Self::memo_unsound`].
    ///
    /// Maintained by [`Self::emit`], which saves and restores it around the
    /// dispatch, so a memo point placed anywhere inside one node's emission sees
    /// that node's verdict. Every `memo_point` call site asks about the node
    /// being dispatched and asks before recursing into children, which is what
    /// makes one flag enough.
    memo_unsound_here: bool,
    /// The leading class-run loop whose first `min` characters `next_start` has
    /// already confirmed, as the address of its class and that minimum.
    ///
    /// The address identifies the one loop the scan speaks for; a different
    /// loop over an equal class is not it.
    pub(in crate::emit) fuse_run: Option<(*const CharClass, u32)>,
    /// Whether the fused scanner returns the byte endpoint of the confirmed
    /// characters instead of relying on their being one byte each.
    pub(in crate::emit) fuse_run_end: bool,
    /// The plain and run-fused entry points for [`Self::fuse_run`]'s loop, once
    /// it has been emitted, with the fused one's index in [`Self::funcs`] so
    /// that it can be dropped again if it turns out to be unreachable.
    pub(in crate::emit) fused: Option<(Ident, Ident, usize)>,
    /// Nesting depth inside the *body* of a general loop.
    ///
    /// Memoizing there would be unsound. A loop body's `decide` reads the loop's
    /// progress slot, so a vertex under it can return different answers at the
    /// same position depending on where the current iteration began — exactly the
    /// dependence on state beyond `(vertex, pos)` that memoization assumes away.
    pub(in crate::emit) loop_body: usize,
    /// Exact ASCII bytes that the current concatenation suffix can consume first.
    ///
    /// A vectorized greedy loop uses these to skip impossible give-back positions
    /// with a reverse SIMD scan instead of invoking its continuation per character.
    pub(in crate::emit) loop_backtrack_candidates: Option<Vec<u8>>,
    /// A broad first class that cannot be represented by the exact-byte list.
    pub(in crate::emit) loop_backtrack_ranges: Option<(Vec<(u8, u8)>, bool)>,
    /// Whether equivalent suffix matches allow candidate positions to be tried
    /// from the front of the loop rather than in greedy reverse order.
    pub(in crate::emit) loop_backtrack_forward: bool,
    /// Bytes required by every consuming alternative in an otherwise optional
    /// suffix ending at the current line.
    pub(in crate::emit) lazy_line_end_triggers: Option<Vec<u8>>,
    /// The capture group each subroutine call may name, by number.
    ///
    /// Filled in before emission from the *reduced* tree, because a call may
    /// appear before -- or inside -- the group it names, and the emitter walks
    /// the tree only once.
    pub(in crate::emit) subroutine_bodies: HashMap<u32, Node>,
    /// The entry point emitted for each called group, once it has been reached.
    ///
    /// The name is reserved and recorded *before* the body is compiled, which is
    /// what lets a recursive call inside that body name the function it is
    /// already inside.
    pub(in crate::emit) subroutine_entries: BTreeMap<u32, Ident>,
    /// The `Caps` slot each called group uses for its recursion guard, holding
    /// `(position, depth)` for the innermost active call.
    pub(in crate::emit) subroutine_slots: HashMap<u32, CaptureSlot>,
}

/// A slot proven to belong to one concrete emitted `Caps` layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::emit) struct CaptureSlot(usize);

impl CaptureSlot {
    #[cfg(test)]
    pub(in crate::emit) const fn index(self) -> usize {
        self.0
    }
}

impl ToTokens for CaptureSlot {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        Literal::usize_unsuffixed(self.0).to_tokens(tokens);
    }
}

/// Operation-local capture layout and checked scratch-slot allocator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::emit) struct CaptureLayout {
    user_slots: usize,
    next_slot: usize,
}

impl CaptureLayout {
    pub(in crate::emit) const fn new(user_slots: usize) -> Self {
        Self {
            user_slots,
            next_slot: user_slots,
        }
    }

    pub(in crate::emit) fn user_slot(self, index: u32) -> Result<CaptureSlot, String> {
        let index = index as usize;
        if index < self.user_slots {
            Ok(CaptureSlot(index))
        } else {
            Err(format!(
                "capture slot {index} is not present in this operation's {}-slot layout",
                self.user_slots
            ))
        }
    }

    fn alloc_scratch(&mut self) -> CaptureSlot {
        let slot = CaptureSlot(self.next_slot);
        self.next_slot += 1;
        slot
    }

    pub(in crate::emit) const fn len(self) -> usize {
        self.next_slot
    }
}

impl Emitter {
    pub(in crate::emit) fn new(rt: TokenStream, dir: Dir, caps_base: usize) -> Self {
        Self {
            counter: 0,
            funcs: Vec::new(),
            alternation_switches: 0,
            rt,
            dir,
            capture_layout: CaptureLayout::new(caps_base),
            line_terminator: b'\n',
            unset_backref: UnsetBackref::Fail,
            completed_capture_conditionals: false,
            open_conditional_captures: HashMap::new(),
            preserve_consuming_captures: false,
            bytes: false,
            memo: false,
            budget: false,
            trampoline: false,
            memo_points: 0,
            memo_nodes: HashSet::new(),
            memo_unsound: HashSet::new(),
            memo_unsound_here: false,
            fuse_run: None,
            fuse_run_end: false,
            fused: None,
            loop_body: 0,
            loop_backtrack_candidates: None,
            loop_backtrack_ranges: None,
            loop_backtrack_forward: false,
            lazy_line_end_triggers: None,
            subroutine_bodies: HashMap::new(),
            subroutine_entries: BTreeMap::new(),
            subroutine_slots: HashMap::new(),
        }
    }

    /// Whether this pattern has spent its build-time allowance.
    ///
    /// Exhaustion is not an error, exactly as it is not for `MAX_REDUCE_WORK`:
    /// the counted loop form is semantically identical to the unrolled one, so
    /// crossing the line leaves a matcher that is merely a little slower to run
    /// and vastly cheaper to compile. `funcs` is the meter because it is the
    /// thing that grows — every unrolled copy of a loop body lands there, and a
    /// copy that emits five functions is charged five.
    pub(in crate::emit) fn over_budget(&self) -> bool {
        self.funcs.len() >= MAX_EMIT_FUNCS
    }

    /// The type the generated functions take in their `caps` parameter.
    pub(in crate::emit) fn ctx_ty(&self) -> TokenStream {
        if self.trampoline {
            quote! { CtxPtr<'_, '_> }
        } else if self.memo || self.budget {
            quote! { Ctx }
        } else {
            quote! { Caps }
        }
    }

    pub(in crate::emit) fn step_guard(&self) -> TokenStream {
        if self.budget {
            quote! {
                if !caps.budget.step() {
                    return ::core::option::Option::None;
                }
            }
        } else {
            quote! {}
        }
    }

    /// The statement a prefilter uses to build the context it passes to a
    /// matcher chain.
    pub(in crate::emit) fn scratch_decl(&self, rt: &TokenStream) -> TokenStream {
        let memo = self
            .memo
            .then(|| quote! { let mut scratch_memo = #rt::Memo::disabled(); });
        let budget = self
            .budget
            .then(|| quote! { let scratch_budget = #rt::WorkBudget::new(); });
        let fields = [
            self.memo.then(|| quote! { memo: &mut scratch_memo, }),
            self.budget.then(|| quote! { budget: &scratch_budget, }),
        ];
        if self.memo || self.budget {
            quote! {
                let mut scratch_caps: Caps = [::core::option::Option::None; NCAPS];
                #memo
                #budget
                let mut scratch = Ctx { caps: &mut scratch_caps, #(#fields)* };
            }
        } else {
            quote! { let mut scratch: Caps = [::core::option::Option::None; NCAPS]; }
        }
    }

    /// The `Ctx` definition, or nothing when this matcher does not memoize.
    ///
    /// `Ctx` indexes exactly like `Caps` does, which is what lets the whole
    /// emitter write `caps[slot]` and `f(bytes, caps, pos)` once and stay correct
    /// whether or not a memo table is being carried alongside.
    pub(in crate::emit) fn ctx_def(&self, rt: &TokenStream) -> TokenStream {
        if !self.memo && !self.budget {
            return quote! {};
        }
        let memo = self.memo.then(|| quote! { pub memo: &'a mut #rt::Memo, });
        let budget = self
            .budget
            .then(|| quote! { pub budget: &'a #rt::WorkBudget, });
        let trampoline = self.trampoline.then(|| {
            let dispatch = self.subroutine_entries.iter().map(|(index, entry)| {
                quote! { #index => #rt::Box::pin(#entry(bytes, caps, request.pos)), }
            });
            quote! {
                #[derive(Clone, Copy)]
                pub struct CtxPtr<'borrow, 'ctx>(
                    *mut Ctx<'ctx>,
                    ::core::marker::PhantomData<&'borrow mut Ctx<'ctx>>,
                );

                impl<'borrow, 'ctx> ::core::ops::Deref for CtxPtr<'borrow, 'ctx> {
                    type Target = Ctx<'ctx>;
                    #[inline]
                    fn deref(&self) -> &Self::Target {
                        // SAFETY: `run_cps` polls only one frame at a time, and
                        // the originating `Ctx` outlives the whole trampoline.
                        unsafe { &*self.0 }
                    }
                }

                impl<'borrow, 'ctx> ::core::ops::DerefMut for CtxPtr<'borrow, 'ctx> {
                    #[inline]
                    fn deref_mut(&mut self) -> &mut Self::Target {
                        // SAFETY: suspended frames are not polled while this
                        // mutable reference is live.
                        unsafe { &mut *self.0 }
                    }
                }

                type CpsFuture<'a> = ::core::pin::Pin<
                    #rt::Box<
                        dyn ::core::future::Future<Output = ::core::option::Option<usize>> + 'a,
                    >,
                >;

                #[inline]
                fn ctx_ptr<'borrow, 'ctx>(
                    ctx: &'borrow mut Ctx<'ctx>,
                ) -> CtxPtr<'borrow, 'ctx> {
                    CtxPtr(ctx, ::core::marker::PhantomData)
                }

                fn run_cps<'a, 'ctx>(
                    bytes: &'a [u8],
                    mut caps: CtxPtr<'a, 'ctx>,
                    first: CpsFuture<'a>,
                ) -> ::core::option::Option<usize> {
                    let mut stack: #rt::Vec<CpsFuture<'a>> = #rt::Vec::new();
                    let mut current = first;
                    let mut task = ::core::task::Context::from_waker(
                        ::core::task::Waker::noop(),
                    );
                    loop {
                        match current.as_mut().poll(&mut task) {
                            ::core::task::Poll::Ready(result) => {
                                let ::core::option::Option::Some(parent) = stack.pop() else {
                                    return result;
                                };
                                caps.call_result = ::core::option::Option::Some(result);
                                current = parent;
                            }
                            ::core::task::Poll::Pending => {
                                let request = caps
                                    .call_request
                                    .take()
                                    .expect("a suspended regexity matcher must request a subroutine");
                                stack.push(current);
                                current = match request.index {
                                    #( #dispatch )*
                                    _ => unreachable!("parser validated every subroutine index"),
                                };
                            }
                        }
                    }
                }

            }
        });
        let call_fields = self.trampoline.then(|| {
            quote! {
                pub call_request: ::core::option::Option<CallRequest>,
                pub call_result: ::core::option::Option<::core::option::Option<usize>>,
            }
        });
        let request = self.trampoline.then(|| {
            quote! {
                #[derive(Clone, Copy)]
                pub struct CallRequest {
                    pub index: u32,
                    pub pos: usize,
                }
            }
        });
        quote! {
            #request

            pub struct Ctx<'a> {
                pub caps: &'a mut Caps,
                #memo
                #budget
                #call_fields
            }

            impl ::core::ops::Index<usize> for Ctx<'_> {
                type Output = ::core::option::Option<(usize, usize)>;
                #[inline]
                fn index(&self, i: usize) -> &Self::Output {
                    &self.caps[i]
                }
            }

            impl ::core::ops::IndexMut<usize> for Ctx<'_> {
                #[inline]
                fn index_mut(&mut self, i: usize) -> &mut Self::Output {
                    &mut self.caps[i]
                }
            }

            #trampoline
        }
    }

    /// Wrap `cont` in a memo point, or return it unchanged when memoization is
    /// off or would be unsound here.
    ///
    /// Called on the continuation shared by the branches of an alternation that
    /// could not be compiled to a first-byte switch. That continuation is the one
    /// vertex the branches all lead to, so it is where a re-entry at an
    /// already-failed position shows up — and collapsing that re-entry is what
    /// turns the exponential re-exploration into linear work.
    pub(in crate::emit) fn memo_point(&mut self, cont: &Ident) -> Ident {
        let Some(point) = self.alloc_memo_point() else {
            return cont.clone();
        };
        let point = Literal::usize_unsuffixed(point);
        let cont = cont.clone();
        self.push_fn(
            "memo",
            quote! {
                if caps.memo.failed(#point, pos) {
                    return ::core::option::Option::None;
                }
                let r = #cont(bytes, caps, pos);
                if r.is_none() {
                    caps.memo.mark(#point, pos);
                }
                r
            },
        )
    }

    /// Emit `node` with memoization suppressed, for use inside a general loop's
    /// body. Everything between the loop's slot write and `decide`'s slot read
    /// answers differently depending on where the iteration began, so it is off
    /// limits to a table keyed only on position; see `Emitter::loop_body`.
    pub(in crate::emit) fn emit_in_loop_body(&mut self, node: &Node, cont: &Ident) -> Ident {
        self.loop_body += 1;
        let r = self.emit(node, cont);
        self.loop_body -= 1;
        r
    }

    /// Reserve a memo point index, or return `None` when memoization is off or
    /// would be unsound here.
    ///
    /// [`Self::memo_point`] wraps a continuation function, which is what a
    /// vertex reached by a call needs. A driver that reaches its own re-entry by
    /// iterating rather than by calling has no function to wrap and needs the
    /// bare index instead, so both go through this.
    pub(in crate::emit) fn alloc_memo_point(&mut self) -> Option<usize> {
        if !self.memo || self.loop_body > 0 || self.memo_unsound_here {
            return None;
        }
        let point = self.memo_points;
        self.memo_points += 1;
        Some(point)
    }

    /// Reserve a `Caps` slot for a loop's progress bookkeeping.
    pub(in crate::emit) fn alloc_slot(&mut self) -> CaptureSlot {
        self.capture_layout.alloc_scratch()
    }

    /// Resolve a user capture through this operation's concrete layout.
    pub(in crate::emit) fn capture_slot(&self, index: u32) -> Result<CaptureSlot, String> {
        self.capture_layout.user_slot(index)
    }

    pub(in crate::emit) fn fresh(&mut self, prefix: &str) -> Ident {
        let id = self.counter;
        self.counter += 1;
        Ident::new(&format!("{prefix}_{id}"), Span::call_site())
    }

    /// Emit a continuation.
    ///
    /// The unconditional `#[inline]` is a measured choice, not a default. Three
    /// alternative policies were run against the whole 104-case instruction-count
    /// suite and all were closed:
    ///
    /// - No attribute at all regressed six cases — `backtrack/backref` +16.5%,
    ///   `loop/general` +11.9%, `backtrack/backref-casei-long` +7.9%,
    ///   `surface/captures-read` +6.3%, `surface/captures` +2.8%,
    ///   `length/uuid-accept` +1.4% — against one 1.8% gain.
    /// - Attributing only bodies at or under 200 characters reproduced those
    ///   deltas exactly, so the whole benefit sits in the 200–400 band.
    /// - Attributing only bodies at or under 400 characters, which drops the
    ///   attribute from 966 of the 8199 functions the suite emits, moved no case
    ///   by more than 1% and bought nothing elsewhere either: a clean build took
    ///   43.7s against 42.0s and the bench binary grew from 2,159,200 to
    ///   2,160,320 bytes.
    /// - `#[inline(always)]` on bodies at or under 200 characters likewise moved
    ///   no case, so LLVM was already taking the small leaves.
    ///
    /// `#[cold]` has no site here. It wants an arm reachable only after a failure,
    /// and this emitter has none: backtracking is the `None` return of the CPS
    /// chain, so every function `push_fn` builds is on a success path.
    pub(in crate::emit) fn push_fn(&mut self, prefix: &str, body: TokenStream) -> Ident {
        let name = self.fresh(prefix);
        let ctx = self.ctx_ty();
        let step = self.step_guard();
        let asynchronous = self.trampoline.then(|| quote! { async });
        let caps = if self.trampoline {
            quote! { mut caps: #ctx }
        } else {
            quote! { caps: &mut #ctx }
        };
        self.funcs.push(quote! {
            #[inline]
            #asynchronous fn #name(bytes: &[u8], #caps, pos: usize) -> ::core::option::Option<usize> {
                #step
                #body
            }
        });
        name
    }

    /// Emit a lazily-built module-level `RangeScanner` and return the name of the
    /// accessor function for it.
    ///
    /// Construction runs CPU feature detection, so it must happen once rather than
    /// per call; the `OnceLock` is the same pattern `next_start` uses.
    pub(in crate::emit) fn push_static_scanner(&mut self, init: TokenStream) -> Ident {
        let rt = self.rt.clone();
        let name = self.fresh("scanner");
        let cell = Ident::new(
            &format!("{}_CELL", name.to_string().to_uppercase()),
            Span::call_site(),
        );
        self.funcs.push(quote! {
            static #cell: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
            #[inline]
            fn #name() -> &'static #rt::RangeScanner {
                #cell.get_or_init(|| #init)
            }
        });
        name
    }

    /// Compile `node` so that, after matching at `pos`, it calls `cont`.
    pub(in crate::emit) fn emit(&mut self, node: &Node, cont: &Ident) -> Ident {
        // A loop that can match several lengths hands its continuation more than
        // one position to try, so that continuation is re-entered once per way of
        // spelling the text before it. Two such loops in sequence multiply, which
        // is the whole of the exponential; memoizing the shared continuation is
        // what collapses it back to linear.
        //
        // Atomic loops are exempt because they never give a second answer, which
        // is also why the auto-atomicity pass in `reduce` keeps the common
        // `\d+`-style patterns out of here entirely.
        //
        // A backreference reads a capture slot, which is state the table's
        // `(point, pos)` key does not carry, so a point that one can reach has
        // to be declined. Which points those are is settled ahead of emission by
        // a liveness pass, because the answer for a loop's re-entry depends on
        // its body and that body is compiled after the point is placed.
        let outer_unsound = self.memo_unsound_here;
        self.memo_unsound_here = self.memo_unsound.contains(&ptr::from_ref(node));
        let cont = &if self.memo_nodes.contains(&ptr::from_ref(node)) {
            self.memo_point(cont)
        } else {
            cont.clone()
        };
        let emitted = match node {
            Node::Empty => cont.clone(),
            Node::Nothing => self.push_fn(
                "nothing",
                quote! {
                    let _ = (bytes, caps, pos);
                    ::core::option::Option::None
                },
            ),
            Node::One(c) => self.emit_one(*c, cont),
            Node::Notone(c) => self.emit_notone(*c, cont),
            Node::Set(cc) => self.emit_set(cc, cont),
            Node::Multi(s) => self.emit_multi(s, cont),
            Node::Anchor(a) => self.emit_anchor(*a, cont),
            Node::Boundary(b) => self.emit_boundary(*b, cont),
            Node::Concatenate(children) => self.emit_concat(children, cont),
            Node::Alternate(branches) => self.emit_alternate(branches, cont),
            Node::SingleLoop {
                unit,
                min,
                max,
                kind,
            } => {
                let candidates = self.loop_backtrack_candidates.clone();
                let candidate_ranges = self.loop_backtrack_ranges.clone();
                let lazy_line_end_triggers = self.lazy_line_end_triggers.clone();
                self.emit_single_loop_with_candidates(
                    unit,
                    *min,
                    *max,
                    *kind,
                    cont,
                    candidates.as_deref(),
                    candidate_ranges.as_ref(),
                    self.loop_backtrack_forward,
                    lazy_line_end_triggers.as_deref(),
                )
            }
            Node::Loop {
                child,
                min,
                max,
                kind,
            } => self.emit_general_loop(child, *min, *max, *kind, cont),
            Node::Capture { number, child, .. } => self.emit_capture(*number, child, cont),
            Node::Atomic(child) => self.emit_atomic(child, cont),
            Node::Lookaround {
                negative,
                behind,
                child,
            } => self.emit_lookaround(*negative, *behind, child, cont),
            Node::Backreference { index, ignore_case } => {
                self.emit_backreference(*index, *ignore_case, cont)
            }
            Node::SubroutineCall { index } => self.emit_subroutine_call(*index, cont),
            Node::MatchStartReset => self.emit_match_start_reset(cont),
            Node::BackreferenceConditional { index, yes, no } => {
                self.emit_backref_conditional(*index, yes, no, cont)
            }
            Node::ExpressionConditional { cond, yes, no } => {
                self.emit_expr_conditional(cond, yes, no, cont)
            }
        };
        self.memo_unsound_here = outer_unsound;
        emitted
    }

    pub(in crate::emit) fn accept_ident(&mut self) -> Ident {
        let name = self.fresh("accept");
        let ctx = self.ctx_ty();
        let step = self.step_guard();
        let asynchronous = self.trampoline.then(|| quote! { async });
        let caps = if self.trampoline {
            quote! { mut caps: #ctx }
        } else {
            quote! { caps: &mut #ctx }
        };
        self.funcs.push(quote! {
            #[inline]
            #asynchronous fn #name(_bytes: &[u8], #caps, pos: usize) -> ::core::option::Option<usize> {
                #step
                ::core::option::Option::Some(pos)
            }
        });
        name
    }
}
