# Coverage triage

One coverage run, triaged. Produced by `./crates/regexity/docs/coverage.sh`,
which is not wired to any gate and is not run on every push — see that script's
header for why, and for the two ways its numbers mislead.

The run this file triages: **95.9% region coverage** across the workspace, with
**346 source lines reached by no test**. That number is not the finding. The
finding is what those lines turned out to be, which is what this file records.

Every entry is disposed of in one of three ways: **fixed** here, **filed** as a
backlog item, or **accepted** with a reason. Nothing is left as "low coverage".

## Fixed

The cases are grouped under `api_io`, `api_replace_split`, and `api_streaming`
in `crates/regexity/tests/`.

The alarming one is the last: **the dynamic `Replacer` path had no test at
all.** Every replacement in the estate was a string, and a string answers
`as_template` with `Some`, so `Regex::replace_all`, `replacen`, both of their
right-to-left twins, and `Window::push_replace`/`finish_replace` all took the
template branch every time. The `else` arms were dead, and so were all six
hand-written `replace_append` impls.

| Region | What had no test |
| --- | --- |
| `push.rs:70-121` | Every `PushMatch` accessor: `range`, `as_haystack`, `as_bytes`, `len`, `is_empty`, `as_str` |
| `sink.rs:106-112,194,249-276` | `Sink for &mut S`, `Fields::as_slice`, `from_fn` and its `Sink` impl |
| `captures.rs:225-227` | `IntoIterator for &Captures` |
| `io.rs:232` | The `Err` arm of the block loop, and that `Interrupted` is retried rather than reported |
| `lib.rs:873-875` | `no_named_groups`, which generated code names |
| `replacer.rs:56-108` | All six `Replacer::replace_append` impls |
| `regex.rs:322-324`, `window.rs:302-304` | The non-template arms of replacement, forward and right-to-left, batch and streaming |

## Filed

| Item | Regions |
| --- | --- |
| Closed (constructor seam tested in `prefilter::tests`) | The panic arms of the infallible prefilter constructors (`prefilter.rs:built` and `Prefilter::new_with_builder`) are covered through unit-tested failure injection; `literal_set.rs` and `set_prefilter.rs` delegate to the same `built` helper. |

## Accepted

**Assertion-failure arms.** By far the largest group. `assert_eq!`'s message
arguments are a separate region from the comparison, so every passing assertion
with a formatted message leaves one uncovered line: `case_fold.rs:302,314`,
`simd/ci_substring.rs:336,414`, `simd/ci_teddy.rs:439`, `unicode.rs:772`,
`unicode_props.rs:629-632`, `coverage_tests/syntax.rs:149`, and most of
`crates/regexity_differential_tests/src/*`. Reaching them means a test failed. Likewise
`coverage_tests/support.rs:21,29`, which are the `panic!` arms of `ok()` and
`ok_in()`.

**Feature-gated diagnostics.** `parser/escape.rs:301`, the arm that names the
one Unicode-category feature a `\p{...}` needs. `disabled_property_feature_errors`
covers it, but only in a build with a category switched off, which is what the
`features` matrix in `ci.yml` supplies; `coverage.sh` runs `--all-features`, so
every name resolves and the arm is never taken. The same run reports
`unicode_props.rs:754-756` for the same reason.

**An unreachable backstop.** `parser/class.rs:45`, the bracket check at the end
of `parse_class_bracket`. Every unterminated class is diagnosed earlier, by
`parse_class_atom`, with the same message -- confirmed by deleting the check and
watching the whole suite still pass. It is kept rather than removed because a
future operand loop that *can* stop elsewhere would otherwise accept the class
silently; the comment there says so.

**Test doubles.** `helpers/search.rs:417-452` and `split.rs:87-117` are stub
`Regex` impls written for one unit test; the methods that test does not call are
`unimplemented!()` or constants. `simd/ci_teddy.rs:425` is a `continue` for
inputs the constructor declines, which the generator happens never to produce.

**The watchdog's breach path** (`regexity_fuzz_tests/src/watchdog.rs`, ~40 lines). It
*is* tested, by `the_watchdog_aborts_and_names_the_case` — but that test asserts
the child dies of `SIGABRT`, and a process that aborts never writes its profile.
The coverage tool cannot see a path whose entire purpose is to not return. Read
this block as covered.

**The oracle bridge** (`regexity_fuzz_tests/src/engine.rs`). Two sub-cases: the
.NET project build at `:63-107` runs only when `REGEXITY_DOTNET_ORACLE_BIN` is
unset, which is not how the sweeps are invoked here; and the error arms at
`:375-427` report a broken driver, which is the situation T15's bound exists to
survive rather than a situation to manufacture on every run.

**`Window`'s `Debug` impl** (`window.rs:72-80`) and **`ParseError`'s `Display`**
(`parser/parse_error.rs:17-19`). `ParseError` is crate-internal and always
converted to `CompileError` before anyone renders it; `CompileError`'s own
`Display` is tested. Formatting for debuggers is not worth an assertion that
would only pin its wording.

**Generated-code monomorphizations.** Not in the list above, but worth writing
down because it is why the raw tool output is unreadable: the function-level
report has 120,335 zero-count entries out of 265,370, almost all of them one
generic runtime helper instantiated for one generated matcher that does not call
it. `coverage.sh` merges by line for this reason.
