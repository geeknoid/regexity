//! Lowering-only choices derived from the complete operation portfolio.

#[expect(
    clippy::struct_excessive_bools,
    reason = "these independent semantic switches cannot be represented as exclusive states"
)]
/// Inputs that determine which public runtime implementation shape is needed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RuntimeShapeInput {
    pub(crate) reverse: bool,
    pub(crate) span_matcher: bool,
    pub(crate) span_count: bool,
    pub(crate) hybrid_dfa: bool,
    pub(crate) hybrid_dfa_needs_memo: bool,
    pub(crate) specialized_count: bool,
    pub(crate) capture_prefilter: bool,
    pub(crate) resettable_start: bool,
}

/// Backend-neutral counterpart of `RegexImplShape`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SelectedRuntimeShape {
    Forward,
    ForwardMemo,
    ForwardReset,
    ForwardSpan,
    ForwardSpanMemo,
    ForwardPrefilter,
    ForwardPrefilterCount,
    Backward,
}

pub(crate) const fn select_runtime_shape(input: RuntimeShapeInput) -> SelectedRuntimeShape {
    if input.reverse {
        SelectedRuntimeShape::Backward
    } else if input.span_matcher && (input.span_count || input.specialized_count) {
        SelectedRuntimeShape::ForwardSpanMemo
    } else if input.span_matcher {
        SelectedRuntimeShape::ForwardSpan
    } else if input.hybrid_dfa && (input.hybrid_dfa_needs_memo || input.specialized_count) {
        SelectedRuntimeShape::ForwardSpanMemo
    } else if input.hybrid_dfa {
        SelectedRuntimeShape::ForwardSpan
    } else if input.capture_prefilter && input.specialized_count {
        SelectedRuntimeShape::ForwardPrefilterCount
    } else if input.capture_prefilter {
        SelectedRuntimeShape::ForwardPrefilter
    } else if input.specialized_count {
        SelectedRuntimeShape::ForwardMemo
    } else if input.resettable_start {
        SelectedRuntimeShape::ForwardReset
    } else {
        SelectedRuntimeShape::Forward
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_shape_selection_is_independent_of_tokens() {
        assert_eq!(
            select_runtime_shape(RuntimeShapeInput {
                reverse: false,
                span_matcher: true,
                span_count: true,
                hybrid_dfa: false,
                hybrid_dfa_needs_memo: false,
                specialized_count: false,
                capture_prefilter: false,
                resettable_start: false,
            }),
            SelectedRuntimeShape::ForwardSpanMemo
        );
    }

    #[test]
    fn hybrid_dfa_shape_publishes_a_selected_specialized_count() {
        let base = RuntimeShapeInput {
            reverse: false,
            span_matcher: false,
            span_count: false,
            hybrid_dfa: true,
            hybrid_dfa_needs_memo: false,
            specialized_count: true,
            capture_prefilter: false,
            resettable_start: false,
        };
        assert_eq!(
            select_runtime_shape(base),
            SelectedRuntimeShape::ForwardSpanMemo
        );
        assert_eq!(
            select_runtime_shape(RuntimeShapeInput {
                specialized_count: false,
                ..base
            }),
            SelectedRuntimeShape::ForwardSpan
        );
        assert_eq!(
            select_runtime_shape(RuntimeShapeInput {
                hybrid_dfa_needs_memo: true,
                specialized_count: false,
                ..base
            }),
            SelectedRuntimeShape::ForwardSpanMemo
        );
    }

    #[test]
    fn span_and_capture_prefilter_shapes_publish_specialized_count() {
        let base = RuntimeShapeInput {
            reverse: false,
            span_matcher: true,
            span_count: false,
            hybrid_dfa: false,
            hybrid_dfa_needs_memo: false,
            specialized_count: true,
            capture_prefilter: false,
            resettable_start: false,
        };
        assert_eq!(
            select_runtime_shape(base),
            SelectedRuntimeShape::ForwardSpanMemo
        );
        assert_eq!(
            select_runtime_shape(RuntimeShapeInput {
                span_matcher: false,
                capture_prefilter: true,
                ..base
            }),
            SelectedRuntimeShape::ForwardPrefilterCount
        );
    }
}
