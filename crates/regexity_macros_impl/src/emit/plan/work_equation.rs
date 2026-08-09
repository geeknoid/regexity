/// A symbolic total-work equation for one candidate, over haystack length `n`
/// (P12).
///
/// This does not carry any input [`super::PlanScore`]/[`super::ComplexityBound`] did not
/// already have; it exists so a caller gets one coherent equation rather than
/// having to recombine a scalar score and a complexity shape by hand. See
/// [`super::PlanCandidate::work_equation`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkEquation {
    /// Provenance of the coefficients in this equation.
    pub calibration: WorkCalibration,
    /// Residual fitted/legacy intercept not represented by a named lowering
    /// term. This keeps existing calibrated ordering while the explicit terms
    /// explain the slope and density sensitivity.
    pub comparison_bias: u64,
    /// One-time cost of constructing and entering the candidate scanner,
    /// independent of `n`. Uses [`PlanScore::setup_cost`](super::PlanScore::setup_cost).
    pub setup_cost: u32,
    /// Residual expected per-byte work not represented by the explicit scan,
    /// candidate, automaton, and publication terms below.
    pub expected_per_byte: u32,
    /// Scanner work per [`Self::density_scale`] bytes.
    pub scan_work: u32,
    /// Zero-candidate scanner work per [`Self::density_scale`] bytes.
    /// `None` preserves [`Self::scan_work`]; `Some(0)` explicitly prices
    /// a scan that short-circuits. Used only by [`Self::sparse_total`].
    pub sparse_scan_work: Option<u32>,
    /// Zero-candidate entry cost, replacing [`Self::setup_cost`] only in
    /// [`Self::sparse_total`]. `None` preserves the shared entry cost.
    /// Residual bias, capture/operation work, and credits still apply.
    pub sparse_setup_cost: Option<u32>,
    /// Scale used by the density terms below. Count-family calibration uses
    /// 1,024-byte units so sub-instruction byte slopes remain representable.
    pub density_scale: u32,
    /// Expected candidate starts per [`Self::density_scale`] bytes.
    pub expected_candidates: u32,
    /// Adversarial candidate starts per [`Self::density_scale`] bytes.
    pub adversarial_candidates: u32,
    /// Work paid for each candidate that reaches the family's verifier.
    pub verifier_work: u32,
    /// Expected bookkeeping paid when a failed candidate restarts scanning.
    pub restart_work: u32,
    /// Active automaton states touched per candidate/byte, where applicable.
    pub automaton_width: u32,
    /// Expected matches published per [`Self::density_scale`] bytes.
    pub expected_matches: u32,
    /// Adversarial matches published per [`Self::density_scale`] bytes.
    pub adversarial_matches: u32,
    /// Work to accumulate or publish one match.
    pub match_publication_cost: u32,
    /// Extra one-time work to publish captures for this operation, copied
    /// from [`PlanScore::capture_cost`](super::PlanScore::capture_cost).
    pub capture_cost: u32,
    /// Work to publish capture slots for one match.
    pub capture_publication_cost: u32,
    /// Operation-specific work paid per [`Self::density_scale`] haystack
    /// bytes: output copying/traversal and retained streaming state.
    pub operation_work: u32,
    /// Work the operation can avoid after its first accepted result.
    pub early_termination_credit: u32,
    /// Work avoided by a bounded replacement/split limit.
    pub limit_credit: u32,
    /// The guaranteed per-byte work ceiling this candidate's
    /// [`super::ComplexityBound`] proves, or `None` when the bound is
    /// [`ComplexityBound::Backtracking`](super::ComplexityBound::Backtracking),
    /// [`ComplexityBound::Unspecified`](super::ComplexityBound::Unspecified),
    /// [`ComplexityBound::PolynomialBytes`](super::ComplexityBound::PolynomialBytes), or a
    /// [`ComplexityBound::LinearWithRestart`](super::ComplexityBound::LinearWithRestart) with neither factor bounded (a
    /// non-linear shape this linear equation cannot represent; see
    /// `crate::emit::plan::cps_bound::CpsWorkBound` for the polynomial
    /// bound's own evaluator).
    /// `worst_case_total(n) = setup_cost + n * worst_case_per_byte +
    /// capture_cost`, when this is `Some`.
    pub worst_case_per_byte: Option<u32>,
    /// The restart factor [`ComplexityBound::LinearWithRestart`](super::ComplexityBound::LinearWithRestart) declares, or
    /// `1` for every bound that does not retry per candidate position. Both
    /// `expected_per_byte` and `worst_case_per_byte` already have this folded
    /// in; it is surfaced separately because P13's regime dispatch prices a
    /// restart factor on its own rather than only as part of one combined
    /// number.
    pub restart_factor: u32,
}

/// How a [`WorkEquation`]'s coefficients were obtained.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkCalibration {
    /// Coefficients were fitted from forced-family instruction measurements
    /// and checked against a disjoint held-out set.
    MeasuredHeldOut,
    /// Terms come from lowering metadata, but have not yet been fitted and
    /// certified against forced-family measurements.
    LoweringDerived,
    /// This candidate still uses the shared/default score rather than
    /// lowering-specific coefficients.
    Uncalibrated,
    /// No competing lowering exists for this operation and pattern, so there
    /// is nothing to calibrate yet.
    SoleEligible,
}

impl WorkEquation {
    const fn scaled(n: u64, rate: u32, scale: u32) -> u64 {
        let scale = if scale == 0 { 1 } else { scale } as u64;
        n.saturating_mul(rate as u64).saturating_add(scale - 1) / scale
    }

    /// This equation's expected total work at haystack length `n`.
    #[must_use]
    pub const fn expected_total(&self, n: u64) -> u64 {
        let candidates = Self::scaled(n, self.expected_candidates, self.density_scale);
        let matches = Self::scaled(n, self.expected_matches, self.density_scale);
        n.saturating_mul(self.expected_per_byte as u64)
            .saturating_add(self.comparison_bias)
            .saturating_add(Self::scaled(n, self.scan_work, self.density_scale))
            .saturating_add(
                candidates.saturating_mul(
                    self.verifier_work
                        .saturating_add(self.automaton_width)
                        .saturating_add(self.restart_work) as u64,
                ),
            )
            .saturating_add(
                matches.saturating_mul(
                    self.match_publication_cost
                        .saturating_add(self.capture_publication_cost) as u64,
                ),
            )
            .saturating_add(Self::scaled(n, self.operation_work, self.density_scale))
            .saturating_add(self.setup_cost as u64)
            .saturating_add(self.capture_cost as u64)
            .saturating_sub(self.early_termination_credit as u64)
            .saturating_sub(self.limit_credit as u64)
    }

    /// Calibrated adversarial-density work, separate from the structural
    /// complexity ceiling returned by [`Self::worst_case_total`].
    #[must_use]
    pub const fn adversarial_total(&self, n: u64) -> u64 {
        let candidates = Self::scaled(n, self.adversarial_candidates, self.density_scale);
        let matches = Self::scaled(n, self.adversarial_matches, self.density_scale);
        n.saturating_mul(self.expected_per_byte as u64)
            .saturating_add(self.comparison_bias)
            .saturating_add(Self::scaled(n, self.scan_work, self.density_scale))
            .saturating_add(
                candidates.saturating_mul(
                    self.verifier_work
                        .saturating_add(self.automaton_width)
                        .saturating_add(self.restart_work) as u64,
                ),
            )
            .saturating_add(
                matches.saturating_mul(
                    self.match_publication_cost
                        .saturating_add(self.capture_publication_cost) as u64,
                ),
            )
            .saturating_add(Self::scaled(n, self.operation_work, self.density_scale))
            .saturating_add(self.setup_cost as u64)
            .saturating_add(self.capture_cost as u64)
            .saturating_sub(self.early_termination_credit as u64)
            .saturating_sub(self.limit_credit as u64)
    }

    /// Calibrated zero-candidate work for held-out sparse haystacks.
    ///
    /// Candidate ranks describe a representative corpus, but an expression can
    /// also see a haystack containing none of its probe byte. P13 uses this
    /// third curve when deriving a density dispatch so the sparse side of a
    /// crossing is not approximated by the training corpus's non-zero floor.
    #[must_use]
    pub const fn sparse_total(&self, n: u64) -> u64 {
        let scan_work = match self.sparse_scan_work {
            Some(work) => work,
            None => self.scan_work,
        };
        let setup_cost = match self.sparse_setup_cost {
            Some(cost) => cost,
            None => self.setup_cost,
        };
        n.saturating_mul(self.expected_per_byte as u64)
            .saturating_add(self.comparison_bias)
            .saturating_add(Self::scaled(n, scan_work, self.density_scale))
            .saturating_add(Self::scaled(n, self.operation_work, self.density_scale))
            .saturating_add(setup_cost as u64)
            .saturating_add(self.capture_cost as u64)
            .saturating_sub(self.early_termination_credit as u64)
            .saturating_sub(self.limit_credit as u64)
    }

    /// This equation's proven worst-case total work at haystack length `n`,
    /// or `None` when [`Self::worst_case_per_byte`] proves nothing.
    ///
    /// This admission ceiling is not a lower bound on comparative cost.
    #[must_use]
    pub const fn worst_case_total(&self, n: u64) -> Option<u64> {
        match self.worst_case_per_byte {
            Some(per_byte) => Some(
                n.saturating_mul(per_byte as u64)
                    .saturating_add(self.setup_cost as u64)
                    .saturating_add(self.capture_cost as u64),
            ),
            None => None,
        }
    }
}
