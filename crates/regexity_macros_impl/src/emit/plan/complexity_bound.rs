/// A structural bound on how much work a backend's execution can do, as a
/// function of the haystack it is given.
///
/// This is the one piece of a candidate's story no existing type already
/// carries: [`super::PlanScore`] orders candidates by expected cost, but says nothing
/// about the shape of the worst case, and that shape is exactly what P12's
/// asymptotic-complexity modelling and T2's geometric-growth gate both need a
/// name for.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComplexityBound {
    /// `O(haystack bytes)`: one table lookup or one byte-set test per byte,
    /// with no per-position retry.
    LinearBytes,
    /// `O(haystack bytes × program states)`: a bounded active-thread walk
    /// (the Pike-VM floor, P8) rather than a backtracking search.
    LinearBytesTimesStates {
        /// The program's state count, so a caller can see the constant factor
        /// this bound carries rather than only its shape.
        states: u32,
    },
    /// `O(candidate positions × validation distance)`: a per-position retry,
    /// whose two factors are named separately because neither one alone
    /// bounds the work. Declared rather than folded into [`Self::LinearBytes`],
    /// per P10's requirement that a restart factor be priced rather than
    /// hidden behind a per-position linear claim -- and, since an unrestricted
    /// restart is `O(n^2)` rather than `O(n)` (an `a*b` miss on an all-`a`
    /// haystack re-reads the whole run from every one of its positions), it
    /// only counts as a *per-byte* proof when one of the two factors is
    /// statically bounded. With neither bounded this is still a proven
    /// worst case, but a quadratic one: see
    /// [`Self::per_byte_worst_case_is_proven`] and
    /// [`Self::worst_case_is_proven`], which draw exactly that distinction.
    LinearWithRestart {
        /// A statically proven ceiling on the bytes one restart's validation
        /// may read before it reports a match or fails, or `None` when a
        /// single attempt can read to the end of the haystack. A pattern of
        /// bounded width bounds this; an unbounded one does not.
        max_validation_bytes: Option<u32>,
        /// A statically proven ceiling on how many positions a restart may be
        /// paid at, independent of haystack length, or `None` when a haystack
        /// can propose a candidate at every position.
        max_candidates: Option<u32>,
    },
    /// `O(haystack bytes)` amortized, via a bounded per-search-call
    /// transition cache that determinizes on demand (F2): a state reached
    /// again within the same search costs one lookup, exactly like
    /// [`Self::LinearBytes`]. The worst case is
    /// `O(haystack bytes × states)` -- the identical bound
    /// [`Self::LinearBytesTimesStates`] names -- reached only when the
    /// haystack drives the search through more distinct states than the
    /// cache ceiling can hold, at which point every further transition is
    /// computed but not remembered rather than growing the cache further.
    /// P12's selection must therefore price this candidate's *worst* case
    /// identically to the Pike-VM floor's, and may only credit the amortized
    /// term within a haystack-size band the cache ceiling is known to cover.
    LazyLinearBytes {
        /// The program's state count, the same constant factor
        /// [`Self::LinearBytesTimesStates`] carries, since this bound's
        /// worst case is that one.
        states: u32,
    },
    /// No static bound: the continuation-passing matcher backtracks with no
    /// provable polynomial degree -- [`crate::emit::analysis::has_ambiguous_general_loop`]'s
    /// catastrophic-backtracking shape (P14).
    Backtracking,
    /// `O(haystack bytes ^ degree)`: a continuation-passing search whose
    /// ambiguity shape is a *bounded* polynomial rather than provably
    /// unbounded (P14). `degree` is derived from
    /// [`crate::emit::analysis::unbounded_ambiguity_exponent`]: an
    /// unanchored search already costs `O(n^2)` by walking every start
    /// position, and each chained ambiguity point beyond the first compounds
    /// one more degree onto that baseline, per that function's own module
    /// docs. Unlike [`Self::Backtracking`], P13's `work_bound(max_haystack_len)`
    /// can be evaluated for this shape (see
    /// [`super::cps_bound::CpsWorkBound`]), which is what lets a
    /// haystack-size band admit CPS rather than only ever excluding it.
    PolynomialBytes {
        /// The proven polynomial degree; see the variant docs.
        degree: u32,
    },
    /// A non-regular CPS matcher guarded by a fixed whole-search step ceiling.
    ///
    /// Candidate retries share this allowance, so the total work cannot exceed
    /// `max_steps` even when the static ambiguity analysis cannot name a
    /// polynomial degree.
    BudgetedSteps {
        /// Maximum generated CPS function entries in one search.
        max_steps: u32,
    },
    /// This attempt's complexity has not yet been modeled: the backend
    /// participates in [`super::BackendPortfolio`] through
    /// [`BackendPortfolio::unconditional`](super::BackendPortfolio::unconditional) rather than through a
    /// `*_plan_candidate` function, which is the outstanding P7/P12
    /// migration this variant names honestly rather than defaulting to a
    /// bound (favorable or not) nothing computed.
    Unspecified,
}

impl ComplexityBound {
    /// Whether this bound proves a *per-byte* worst-case ceiling: work linear
    /// in the haystack, times at most a state count or a restart factor.
    ///
    /// This is the property a scanning operation's safety floor is stated in
    /// terms of (see [`ComplexityFloor`](super::operation::ComplexityFloor)):
    /// a plan with this property cannot be driven superlinear by any
    /// haystack, which is precisely what P12 requires selection to check
    /// before it compares costs at all.
    ///
    /// A restarting candidate qualifies only when one of its two factors is
    /// statically bounded. With a bounded validation distance the total is
    /// `n × distance`; with a bounded candidate count it is `count × n`; with
    /// neither, a haystack that proposes a candidate at every position and
    /// makes every attempt read to the end drives it to `n^2`, which is not a
    /// per-byte ceiling at all -- see [`Self::LinearWithRestart`].
    #[must_use]
    pub const fn per_byte_worst_case_is_proven(self) -> bool {
        match self {
            Self::LinearBytes
            | Self::LinearBytesTimesStates { .. }
            | Self::LazyLinearBytes { .. }
            | Self::BudgetedSteps { .. } => true,
            Self::LinearWithRestart {
                max_validation_bytes,
                max_candidates,
            } => max_validation_bytes.is_some() || max_candidates.is_some(),
            Self::Backtracking | Self::PolynomialBytes { .. } | Self::Unspecified => false,
        }
    }

    /// Whether this bound proves any worst case at all, a polynomial degree
    /// above one included.
    ///
    /// [`Self::Unspecified`] is *not* a proof: an attempt whose complexity
    /// nothing computed is treated as unbounded rather than credited with a
    /// bound it never established. An unbounded-restart
    /// [`Self::LinearWithRestart`] *is* one: retrying a linear attempt at
    /// every position is quadratic, which is a proven polynomial even though
    /// it is not a per-byte ceiling.
    #[must_use]
    pub const fn worst_case_is_proven(self) -> bool {
        self.per_byte_worst_case_is_proven()
            || matches!(
                self,
                Self::PolynomialBytes { .. } | Self::LinearWithRestart { .. }
            )
    }

    /// The polynomial degree in haystack length this bound proves, or `None`
    /// when it proves nothing.
    ///
    /// One place to ask "how badly does this grow" without re-deriving the
    /// answer from the variant at each call site: every per-byte shape is
    /// degree one, an unbounded restart is the quadratic
    /// [`Self::LinearWithRestart`] names, and
    /// [`Self::PolynomialBytes`] carries its own.
    #[must_use]
    pub const fn proven_degree(self) -> Option<u32> {
        match self {
            Self::LinearBytes
            | Self::LinearBytesTimesStates { .. }
            | Self::LazyLinearBytes { .. } => Some(1),
            Self::BudgetedSteps { .. } => Some(0),
            Self::LinearWithRestart { .. } => {
                if self.per_byte_worst_case_is_proven() {
                    Some(1)
                } else {
                    Some(2)
                }
            }
            Self::PolynomialBytes { degree } => Some(degree),
            Self::Backtracking | Self::Unspecified => None,
        }
    }
}
