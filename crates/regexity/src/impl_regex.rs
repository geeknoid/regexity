/// The `impl Regex` block every generated matcher needs, as a `macro_rules!`
/// rather than as tokens the proc macro re-emits per pattern.
///
/// The block is identical for every matcher bar three things: the haystack type,
/// whether matching runs right to left, and which helper answers `count`. Emitting
/// it from the proc macro cost roughly 2.4 KB of token stream per pattern — for a
/// bare literal, more than half of everything generated — and every one of those
/// bytes crosses the proc-macro bridge and is re-parsed by rustc. Here it is
/// parsed once per compilation of this crate and expanded from an AST.
///
/// Not part of the supported API. It is `#[macro_export]`ed because generated code
/// names it through the caller's path to this crate, and `#[doc(hidden)]` because
/// nothing outside `regexity_macros_impl` should invoke it.
///
/// The arms mirror the matcher shapes the emitter produces:
///
/// * `@ltr` — the general forward engine.
/// * `@ltr_count` — a forward engine with an independently selected count
///   entry point.
/// * `@ltr_reset` — the general forward engine for a pattern containing `\K`,
///   which additionally sets `Regex::MATCH_START_RESET`.
/// * `@ltr_memo` — a capture-free forward engine that retains failure
///   memoization across counting iterations.
/// * `@ltr_span` — a forward engine whose whole-span path skips capture recovery.
/// * `@rtl` — the general reverse engine, which additionally sets
///   `Regex::RIGHT_TO_LEFT`.
/// * `@set` — a pure literal alternation, where the literal set counts matches
///   itself and there is nothing to iterate.
///
/// `@ltr` and `@rtl` take an optional trailing expression: the matcher's
/// name-to-index resolver. Patterns with no named groups omit it and inherit
/// [`no_named_groups`](crate::_private::no_named_groups), so that a matcher which can never
/// be asked for a name by index emits no resolver of its own.
#[doc(hidden)]
#[macro_export]
macro_rules! impl_regex {
    (@ltr $ty:ty, $m:ident, $hay:ty, $utf8:expr) => {
        $crate::impl_regex!(@ltr $ty, $m, $hay, $utf8, $crate::_private::no_named_groups);
    };
    (@ltr $ty:ty, $m:ident, $hay:ty, $utf8:expr, $names:expr) => {
        $crate::impl_regex!(@common $ty, $m, $hay, $names, $m::run_from, $m::run_from,
            |bytes, start| $m::run_from(bytes, start).is_some(), {}, haystack, {
            $crate::_private::count_matches::<{ $m::NCAPS }, _>(
                $crate::Haystack::as_bytes(haystack),
                $utf8,
                $m::MIN_LEN,
                $m::run_from,
                !<Self as $crate::Regex<$hay>>::MATCH_START_RESET,
            )
        });
    };
    (@ltr_count $ty:ty, $m:ident, $hay:ty, $utf8:expr) => {
        $crate::impl_regex!(@ltr_count $ty, $m, $hay, $utf8, $crate::_private::no_named_groups);
    };
    (@ltr_count $ty:ty, $m:ident, $hay:ty, $utf8:expr, $names:expr) => {
        $crate::impl_regex!(@common $ty, $m, $hay, $names, $m::run_from, $m::run_from,
            |bytes, start| $m::run_from(bytes, start).is_some(), {}, haystack, {
            $m::count($crate::Haystack::as_bytes(haystack))
        });
    };
    (@ltr_reset $ty:ty, $m:ident, $hay:ty, $utf8:expr) => {
        $crate::impl_regex!(@ltr_reset $ty, $m, $hay, $utf8, $crate::_private::no_named_groups);
    };
    (@ltr_reset $ty:ty, $m:ident, $hay:ty, $utf8:expr, $names:expr) => {
        $crate::impl_regex!(@common $ty, $m, $hay, $names, $m::run_from, $m::run_from,
            |bytes, start| $m::run_from(bytes, start).is_some(),
            { const MATCH_START_RESET: bool = true; }, haystack, {
            $crate::_private::count_matches::<{ $m::NCAPS }, _>(
                $crate::Haystack::as_bytes(haystack),
                $utf8,
                $m::MIN_LEN,
                $m::run_from,
                !<Self as $crate::Regex<$hay>>::MATCH_START_RESET,
            )
        });
    };
    (@ltr_prefilter $ty:ty, $m:ident, $hay:ty, $utf8:expr) => {
        $crate::impl_regex!(@ltr_prefilter $ty, $m, $hay, $utf8, $crate::_private::no_named_groups);
    };
    (@ltr_prefilter $ty:ty, $m:ident, $hay:ty, $utf8:expr, $names:expr) => {
        $crate::impl_regex!(@common $ty, $m, $hay, $names, $m::run_from, $m::run_captures_from,
            |bytes, start| $m::run_from(bytes, start).is_some(), {}, haystack, {
            $crate::_private::count_matches::<{ $m::NCAPS }, _>(
                $crate::Haystack::as_bytes(haystack),
                $utf8,
                $m::MIN_LEN,
                $m::run_from,
                !<Self as $crate::Regex<$hay>>::MATCH_START_RESET,
            )
        });
    };
    (@ltr_prefilter_count $ty:ty, $m:ident, $hay:ty, $utf8:expr) => {
        $crate::impl_regex!(@ltr_prefilter_count $ty, $m, $hay, $utf8, $crate::_private::no_named_groups);
    };
    (@ltr_prefilter_count $ty:ty, $m:ident, $hay:ty, $utf8:expr, $names:expr) => {
        $crate::impl_regex!(@common $ty, $m, $hay, $names, $m::run_from, $m::run_captures_from,
            |bytes, start| $m::run_from(bytes, start).is_some(), {}, haystack, {
            $m::count($crate::Haystack::as_bytes(haystack))
        });
    };
    (@ltr_memo $ty:ty, $m:ident, $hay:ty, $utf8:expr) => {
        $crate::impl_regex!(@ltr_memo $ty, $m, $hay, $utf8, $crate::_private::no_named_groups);
    };
    (@ltr_memo $ty:ty, $m:ident, $hay:ty, $utf8:expr, $names:expr) => {
        $crate::impl_regex!(@common $ty, $m, $hay, $names, $m::run_from, $m::run_from,
            |bytes, start| $m::run_from(bytes, start).is_some(), {}, haystack, {
            $m::count($crate::Haystack::as_bytes(haystack))
        });
    };
    (@ltr_span $ty:ty, $m:ident, $hay:ty, $utf8:expr) => {
        $crate::impl_regex!(@ltr_span $ty, $m, $hay, $utf8, $crate::_private::no_named_groups);
    };
    (@ltr_span $ty:ty, $m:ident, $hay:ty, $utf8:expr, $names:expr) => {
        $crate::impl_regex!(@common_span $ty, $m, $hay, $names,
            |bytes, start| $m::run_span_from(bytes, start).is_some(), {}, haystack, {
            $crate::_private::count_spans(
                $crate::Haystack::as_bytes(haystack),
                $utf8,
                $m::MIN_LEN,
                $m::run_span_from,
            )
        });
    };
    (@ltr_span_memo $ty:ty, $m:ident, $hay:ty, $utf8:expr) => {
        $crate::impl_regex!(@ltr_span_memo $ty, $m, $hay, $utf8, $crate::_private::no_named_groups);
    };
    (@ltr_span_memo $ty:ty, $m:ident, $hay:ty, $utf8:expr, $names:expr) => {
        $crate::impl_regex!(@common_span $ty, $m, $hay, $names,
            |bytes, start| $m::run_span_from(bytes, start).is_some(), {}, haystack, {
            $m::count($crate::Haystack::as_bytes(haystack))
        });
    };
    (@ltr_span_operations $ty:ty, $m:ident, $hay:ty, $utf8:expr) => {
        $crate::impl_regex!(@ltr_span_operations $ty, $m, $hay, $utf8, $crate::_private::no_named_groups);
    };
    (@ltr_span_operations $ty:ty, $m:ident, $hay:ty, $utf8:expr, $names:expr) => {
        $crate::impl_regex!(@common_span $ty, $m, $hay, $names,
            $m::run_captures_from, $m::run_span_from_unfiltered,
            |bytes, start| $m::run_span_from(bytes, start).is_some(), {}, haystack, {
            $m::count($crate::Haystack::as_bytes(haystack))
        });
    };
    (@common_span $ty:ty, $m:ident, $hay:ty, $names:expr, $is_match_run:expr, { $($assoc:tt)* }, $h:ident, $count:block) => {
        $crate::impl_regex!(@common_span $ty, $m, $hay, $names,
            $m::run_from, $m::run_span_from, $is_match_run, { $($assoc)* }, $h, $count);
    };
    (@common_span $ty:ty, $m:ident, $hay:ty, $names:expr, $capture_run:path, $sum_run:path, $is_match_run:expr, { $($assoc:tt)* }, $h:ident, $count:block) => {
        #[allow(dead_code, clippy::all, reason = "macro-expanded matcher trait implementation")]
        impl $crate::Regex<$hay> for $ty {
            $($assoc)*

            fn as_str(&self) -> &str { $m::PATTERN }
            fn captures_len(&self) -> usize { $m::NGROUPS }
            fn static_captures_len(&self) -> ::core::option::Option<usize> { $m::STATIC_NGROUPS }
            fn capture_names(&self) -> $crate::CaptureNames<'_> {
                $crate::_private::capture_names_from_slice($m::CAPTURE_NAMES)
            }
            fn is_match(&self, haystack: impl ::core::convert::AsRef<$hay>) -> bool {
                let haystack = haystack.as_ref();
                if $crate::_private::too_short(haystack, 0, $m::MIN_LEN) {
                    return false;
                }
                ($is_match_run)($crate::Haystack::as_bytes(haystack), 0)
            }
            fn is_match_at(
                &self,
                haystack: impl ::core::convert::AsRef<$hay>,
                start: usize,
            ) -> bool {
                let haystack = haystack.as_ref();
                $crate::_private::check_start(haystack, start);
                if start > $crate::Haystack::as_bytes(haystack).len()
                    || $crate::_private::too_short(haystack, start, $m::MIN_LEN)
                {
                    return false;
                }
                ($is_match_run)($crate::Haystack::as_bytes(haystack), start)
            }
            fn find_at<'h>(
                &self,
                haystack: &'h $hay,
                start: usize,
            ) -> ::core::option::Option<$crate::Match<'h, $hay>> {
                $crate::_private::check_start(haystack, start);
                if start > $crate::Haystack::as_bytes(haystack).len()
                    || $crate::_private::too_short(haystack, start, $m::MIN_LEN)
                {
                    return ::core::option::Option::None;
                }
                $m::run_span_from($crate::Haystack::as_bytes(haystack), start)
                    .map(|(s, e)| $crate::Match::new(haystack, s, e))
            }
            fn captures_at<'h>(
                &self,
                haystack: &'h $hay,
                start: usize,
            ) -> ::core::option::Option<$crate::Captures<'h, $hay>> {
                $crate::_private::check_start(haystack, start);
                if start > $crate::Haystack::as_bytes(haystack).len()
                    || $crate::_private::too_short(haystack, start, $m::MIN_LEN)
                {
                    return ::core::option::Option::None;
                }
                let (s, e, caps) = $capture_run($crate::Haystack::as_bytes(haystack), start)?;
                ::core::option::Option::Some($crate::_private::build_captures(
                    s, e, &caps, $m::NGROUPS, $names, haystack,
                ).with_static_captures_len($m::STATIC_NGROUPS))
            }
            fn captures_read_at<'h>(
                &self,
                locs: &mut $crate::CaptureLocations,
                haystack: &'h $hay,
                start: usize,
            ) -> ::core::option::Option<$crate::Match<'h, $hay>> {
                $crate::_private::check_start(haystack, start);
                if start > $crate::Haystack::as_bytes(haystack).len()
                    || $crate::_private::too_short(haystack, start, $m::MIN_LEN)
                {
                    return ::core::option::Option::None;
                }
                let (s, e, caps) = $capture_run($crate::Haystack::as_bytes(haystack), start)?;
                $crate::_private::fill_locations(locs, s, e, &caps, $m::NGROUPS);
                ::core::option::Option::Some($crate::Match::new(haystack, s, e))
            }
            fn count(&self, haystack: impl ::core::convert::AsRef<$hay>) -> usize {
                let $h = haystack.as_ref();
                if $crate::_private::too_short($h, 0, $m::MIN_LEN) {
                    return 0;
                }
                $count
            }
            fn count_span_bytes(&self, haystack: impl ::core::convert::AsRef<$hay>) -> usize {
                let haystack = haystack.as_ref();
                $crate::_private::sum_span_bytes(
                    $crate::Haystack::as_bytes(haystack),
                    <$hay as $crate::Haystack>::UTF8,
                    $m::MIN_LEN,
                    $sum_run,
                )
            }
        }
    };
    (@rtl $ty:ty, $m:ident, $hay:ty, $utf8:expr) => {
        $crate::impl_regex!(@rtl $ty, $m, $hay, $utf8, $crate::_private::no_named_groups);
    };
    (@rtl $ty:ty, $m:ident, $hay:ty, $utf8:expr, $names:expr) => {
        $crate::impl_regex!(@common $ty, $m, $hay, $names, $m::run_from, $m::run_from,
            |bytes, start| $m::run_from(bytes, start).is_some(),
            { const RIGHT_TO_LEFT: bool = true; }, haystack, {
            $crate::_private::count_matches_rtl::<{ $m::NCAPS }, _>(
                $crate::Haystack::as_bytes(haystack),
                $utf8,
                $m::MIN_LEN,
                $m::run_from,
            )
        });
    };
    (@set $ty:ty, $m:ident, $hay:ty) => {
        $crate::impl_regex!(@common $ty, $m, $hay, $crate::_private::no_named_groups, $m::run_from, $m::run_from,
            |bytes, start| $m::run_from(bytes, start).is_some(), {}, haystack, {
            $m::set().count($crate::Haystack::as_bytes(haystack))
        });
    };
    (@ltr_operations $ty:ty, $m:ident, $hay:ty, $utf8:expr) => {
        $crate::impl_regex!(@ltr_operations $ty, $m, $hay, $utf8, $crate::_private::no_named_groups);
    };
    (@ltr_operations $ty:ty, $m:ident, $hay:ty, $utf8:expr, $names:expr) => {
        $crate::impl_regex!(@common $ty, $m, $hay, $names, $m::run_find_from, $m::run_captures_from,
            $m::run_is_match, {}, haystack, {
            $crate::_private::count_matches::<{ $m::NCAPS }, _>(
                $crate::Haystack::as_bytes(haystack),
                $utf8,
                $m::MIN_LEN,
                $m::run_find_from,
                !<Self as $crate::Regex<$hay>>::MATCH_START_RESET,
            )
        });
    };
    (@ltr_operations_count $ty:ty, $m:ident, $hay:ty, $utf8:expr) => {
        $crate::impl_regex!(@ltr_operations_count $ty, $m, $hay, $utf8, $crate::_private::no_named_groups);
    };
    (@ltr_operations_count $ty:ty, $m:ident, $hay:ty, $utf8:expr, $names:expr) => {
        $crate::impl_regex!(@common $ty, $m, $hay, $names, $m::run_find_from, $m::run_captures_from,
            $m::run_is_match, {}, haystack, {
            $m::count($crate::Haystack::as_bytes(haystack))
        });
    };
    (@common $ty:ty, $m:ident, $hay:ty, $names:expr, $find_run:path, $capture_run:path, $is_match_run:expr, { $($assoc:tt)* }, $h:ident, $count:block) => {
        #[allow(dead_code, clippy::all, reason = "macro-expanded matcher trait implementation")]
        impl $crate::Regex<$hay> for $ty {
            $($assoc)*

            fn as_str(&self) -> &str {
                $m::PATTERN
            }

            fn captures_len(&self) -> usize {
                $m::NGROUPS
            }

            fn static_captures_len(&self) -> ::core::option::Option<usize> {
                $m::STATIC_NGROUPS
            }

            fn capture_names(&self) -> $crate::CaptureNames<'_> {
                $crate::_private::capture_names_from_slice($m::CAPTURE_NAMES)
            }

            fn is_match(&self, haystack: impl ::core::convert::AsRef<$hay>) -> bool {
                let haystack = haystack.as_ref();
                let start = if Self::RIGHT_TO_LEFT {
                    $crate::Haystack::as_bytes(haystack).len()
                } else {
                    0
                };
                if $crate::_private::too_short(haystack, start, $m::MIN_LEN) {
                    return false;
                }
                ($is_match_run)($crate::Haystack::as_bytes(haystack), start)
            }

            fn is_match_at(
                &self,
                haystack: impl ::core::convert::AsRef<$hay>,
                start: usize,
            ) -> bool {
                let haystack = haystack.as_ref();
                $crate::_private::check_start(haystack, start);
                if start > $crate::Haystack::as_bytes(haystack).len()
                    || $crate::_private::too_short(haystack, start, $m::MIN_LEN)
                {
                    return false;
                }
                ($is_match_run)($crate::Haystack::as_bytes(haystack), start)
            }

            fn find_at<'h>(
                &self,
                haystack: &'h $hay,
                start: usize,
            ) -> ::core::option::Option<$crate::Match<'h, $hay>> {
                $crate::_private::check_start(haystack, start);
                if start > $crate::Haystack::as_bytes(haystack).len()
                    || $crate::_private::too_short(haystack, start, $m::MIN_LEN)
                {
                    return ::core::option::Option::None;
                }
                $find_run($crate::Haystack::as_bytes(haystack), start)
                    .map(|(s, e, _)| $crate::Match::new(haystack, s, e))
            }

            fn captures_at<'h>(
                &self,
                haystack: &'h $hay,
                start: usize,
            ) -> ::core::option::Option<$crate::Captures<'h, $hay>> {
                $crate::_private::check_start(haystack, start);
                if start > $crate::Haystack::as_bytes(haystack).len()
                    || $crate::_private::too_short(haystack, start, $m::MIN_LEN)
                {
                    return ::core::option::Option::None;
                }
                let (s, e, caps) = $capture_run($crate::Haystack::as_bytes(haystack), start)?;
                ::core::option::Option::Some($crate::_private::build_captures(
                    s,
                    e,
                    &caps,
                    $m::NGROUPS,
                    $names,
                    haystack,
                ).with_static_captures_len($m::STATIC_NGROUPS))
            }

            fn captures_read_at<'h>(
                &self,
                locs: &mut $crate::CaptureLocations,
                haystack: &'h $hay,
                start: usize,
            ) -> ::core::option::Option<$crate::Match<'h, $hay>> {
                $crate::_private::check_start(haystack, start);
                if start > $crate::Haystack::as_bytes(haystack).len()
                    || $crate::_private::too_short(haystack, start, $m::MIN_LEN)
                {
                    return ::core::option::Option::None;
                }
                let (s, e, caps) = $capture_run($crate::Haystack::as_bytes(haystack), start)?;
                $crate::_private::fill_locations(locs, s, e, &caps, $m::NGROUPS);
                ::core::option::Option::Some($crate::Match::new(haystack, s, e))
            }

            // The haystack binding is named by the caller arm rather than here,
            // so that `$count` -- written in that arm's syntax context -- can see
            // it. Macro hygiene would otherwise hide a `haystack` introduced here.
            fn count(&self, haystack: impl ::core::convert::AsRef<$hay>) -> usize {
                let $h = haystack.as_ref();
                if $crate::_private::too_short($h, 0, $m::MIN_LEN) {
                    return 0;
                }
                $count
            }

            fn count_span_bytes(&self, haystack: impl ::core::convert::AsRef<$hay>) -> usize {
                let haystack = haystack.as_ref();
                if Self::RIGHT_TO_LEFT {
                    self.find_iter(haystack).map(|matched| matched.len()).sum()
                } else {
                    $crate::_private::sum_capture_span_bytes::<{ $m::NCAPS }, _>(
                        $crate::Haystack::as_bytes(haystack),
                        <$hay as $crate::Haystack>::UTF8,
                        $m::MIN_LEN,
                        $find_run,
                        !Self::MATCH_START_RESET,
                    )
                }
            }
        }
    };
}
