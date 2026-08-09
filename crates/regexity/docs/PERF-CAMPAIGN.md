# Callgrind `Ir` Performance Campaign — Handoff & Resume Guide

This document captures the exact state of the systematic Callgrind instruction-count (`Ir`) optimization campaign against `regex` so it can be resumed cleanly on another machine without losing context.

## Campaign Objective & Ground Rules

- **Metric:** Optimize strictly for Callgrind `Ir` (instruction count) relative to `regex` (`*_competitive` reference benchmarks). Ignore wall-clock time.
- **Prioritization:** Work systematically from the largest remaining non-forced `Ir` slowdown ratios downward.
- **Batching:** Fix multiple top losers together in a batch, compile the affected benchmark targets once, and validate them in parallel with `./scripts/baseline.rs record`.
- **Working-tree lock:** Never edit files or run `cargo` while `./scripts/baseline.rs record` is executing (its working-tree hash check will abort the capture).
- **Regression hygiene:** Always diff every recorded batch against the prior best for *all* entries in the recorded targets (not just the targeted loser) so regressions on unrelated patterns are caught and reverted immediately.

## Setup on a New Machine

1. Install `valgrind` (for `callgrind`) and `gungraun-runner` matching the `gungraun` version in `Cargo.lock` (currently `0.19.4`):
   ```sh
   cargo install --locked --version 0.19.4 gungraun-runner
   ```
   (Ensure `gungraun-runner` and `valgrind` are on `PATH`.)
2. Note that `perf_baselines/runs/` is gitignored and does not travel via git.
   - To run targeted validation immediately on the top remaining losers below:
     ```sh
     ./scripts/baseline.rs record batch17-val \
       --jobs <workers> --build-jobs <cpus> \
       --bench <target1> --bench <target2> ...
     ```
   - To establish a fresh full baseline on the new machine (635 targets):
     ```sh
     ./scripts/baseline.rs record full-ir-YYYY-MM-DD \
       --jobs <workers> --build-jobs <cpus>
     ```
   - Each report JSON under `perf_baselines/runs/<run>/reports/<target>.json` stores Callgrind `Ir` at:
     `entry["results"]["gungraun.callgrind"]["metrics"]["Ir"]["value"]`
     with `entry["identity"]` formatted as `<target>/<group>/<case>`. Competitor reference entries use `<case>_competitive`.

## Progress Through Batch 16

Measured against the 635-target `full-ir-2026-12-29` baseline:

| Scope | Starting Losses | Verified Wins (through Batch 16) | Remaining |
| --- | ---: | ---: | ---: |
| All cells | 3,833 | **1,020** (26.6%) | 2,813 |
| Non-forced cells | 3,117 | **1,016** (32.6%) | 2,101 (949 unique `(target, group)` pairs) |

*(Forced cells are `forced_*`, `*_forced_*`, `reverse_plans`, `pike_attribution`, and `pike_count_attribution`.)*

### Major Optimizations Already Landed (Batches 1–16)

Keep these intact when continuing; do not duplicate or accidentally regress them:

- **Lazy DFA caching & self-loop skipping** (`crates/regexity/src/helpers/lazy_cache.rs`, `crates/regexity_core/src/lazydfa.rs`): thread-local `NativeLazyCache` + `skip_same_byte_forward`/`skip_same_byte_backward` self-loop acceleration with `no_std` fallback.
- **Case-insensitive SIMD prefilters** (`crates/regexity/src/helpers/simd/ci_teddy.rs`, `crates/regexity/src/helpers/literal/ci_literal_set.rs`, `crates/regexity/src/helpers/literal/prefilter.rs`): 2/3/4-byte `CiTeddy`, `GuardedCiTeddy` for Unicode `ſ`/`K` fold exceptions, and `CiTeddy::new_ci_prefilter` fallback (`<= 24` literals with 3-byte fingerprints, `<= 16` with 2-byte) — **78x** speedup on 13-literal CI alternations (`1.42M -> 18.2k Ir`).
- **Multi-literal & two-literal scanners** (`crates/regexity/src/helpers/literal/literal_set.rs`, `packed_buckets.rs`, `disjoint_suffix_literals.rs`): synthetic-repeat bucket ordering, repeated-byte run skipping (`find_not_byte`), lazy `dense_dfa` in `FewLiterals`, and generalized `count_shared_suffix` supporting unequal lengths (`N != M`) with 4-miss opposite-end prefix absence bailout (`out of( the)? office` `24.9k -> 8.2k Ir`).
- **Fixed-field & path scanners** (`crates/regexity/src/helpers/literal/fixed_field_scans.rs`, `class_scans.rs`, `substring.rs`): hoisted shared leading ASCII run + union edge mask in `count_fixed_opener_field_sequences`, ASCII fast paths in `count_fixed_label_field`, `find_end_prefixed_class_run` improvements, `find_optional_path`, and `contains_short_literal_probe_edges`.
- **Selective Unicode projection guard** (`crates/regexity_macros_impl/src/emit/unicode_count_projection.rs`): emits a selective (`<= 64` lead bytes) Unicode `required_class_guard` at the top of `project_unicode_count` returning `Some(Vec::new())` on miss — **20x** speedup on `\b\d{2,}\.\d+\b` and `\b\d+\.\d{3}\b` (`511k -> 25–26k Ir`).
- **Reverse-end repeated-tail & alternation literal guards** (`crates/regexity_macros_impl/src/emit/regex/count_lower_guarded.rs`, `trait_impl.rs`): `ReverseEndWordCount::RepeatedTail` rejects non-tail ASCII `bytes[len - 2]` and omits redundant `#required_guard` when `hybrid.is_some()` (**65.8x** speedup on `([\n\r][^\S\n\r]*)+$`), and `longest_mandatory_literal`/`mandatory_literal_alternations` handle `Node::Alternate` (**45.5x** speedup on `sourceMappingURL`).
- **Anchored window clamping & specialized count lowerings** (`crates/regexity_macros_impl/src/emit/regex/count_lower_anchored.rs`, `count_detect_*.rs`, `count_lower_*.rs`, `selected.rs`, `specialized.rs`, `ascii_row_count.rs`, `count_acceleration.rs`, `dfa.rs`, `backend_programs.rs`).

### Confirmed Dead Ends from Batch 16 (Reverted — Do Not Repeat)

1. **Unconditional trailing-`\b` `ByteClass::find_adjacent_where` wrapper (`B16-1`):**
   - Caused severe regressions on already-anchored (`^...`, **810x** slower) and literal-prefiltered (`\bassert(ion)?\b`, **23x** slower) patterns because it scanned the full haystack before cheaper guards.
   - Did not fire on `#1` (which is a top-level `Node::Alternate`, not `Node::Concatenate`) or `#3` (which uses a specialized count lowering before `selected.rs`'s `count_fn` wrapper).
2. **Lowering `LiteralSet::new`'s eager `DFA_MIN_PATTERNS` from `1_024` to `65` (`B16-6`):**
   - Fixed `#5` (`^.{0,100}(bot|...)` on `a_run_4096`), **but** regressed `^.{0,100}?(?:DoCoMo|...)` on `literal_dense` by **43x** (`794 -> 34,127 Ir`) because eager `aho_corasick::DFA` construction dominates on short clamped slices.
   - *Better approach for `#5`:* keep `LiteralSet::new` lightweight and lazily build an `aho_corasick::DFA` only when scanning long haystacks (or add a `find_not_byte` run skip for `LiteralSet`'s NFA/fallback path).

## Top 35 Remaining Non-Forced Losers (Start Batch 17 Here)

| # | Ratio | Ours (`Ir`) | `regex` (`Ir`) | Target | Input | Pattern |
| ---: | ---: | ---: | ---: | --- | --- | --- |
| 1 | 65.5x | 4,180,452 | 63,868 | `expressions_rust_nested_repeat_unicode_anchored_003` | `literal_dense` | `(?:\+?1[-.\s]?)?\(?\d{3}\)?[-.\s]?\d{3}[-.\s]?\d{4}\b\|\b\d{3}[-.\s]\d{4}\b\|\b\d{...` |
| 2 | 27.9x | 4,208,665 | 151,102 | `expressions_python_repeat_unicode_000` | `unicode_prose` | `(\S+)\s+(\w+)\s+(\d+)\s+(\d+).*` |
| 3 | 20.3x | 4,523,836 | 222,526 | `expressions_pcre_nested_repeat_unicode_anchored_008` | `alternating` | `[+-]?\d*\.?\d+([eE]?[+-]?\d+)?[df]?\b` |
| 4 | 15.1x | 9,175 | 608 | `expressions_rust_alternation_unicode_001` | `pattern_text` | `<a[^>]*\shref=(?:"([^"]*)"\|'([^']*)'\|([^\s>]*))[^>]*>` |
| 5 | 14.3x | 15,775 | 1,103 | `expressions_pcre_alternation_unicode_anchored_004` | `a_run_4096` | `^.{0,100}(bot\|BUbiNG\|zao\|borg\|DBot\|oegp\|silk\|Xenu\|zeal\|^NING\|CCBot\|crawl\|...` |
| 6 | 11.5x | 6,472 | 565 | `expressions_pcre_repeat_ascii_008` | `pattern_text` | `p[\^]?o[\^]?w[\^]?e[\^]?r[\^]?s[\^]?h[\^]?e[\^]?l\^l` |
| 7 | 11.4x | 448,299 | 39,155 | `expressions_pcre_alternation_unicode_005` | `ascii_prose` | `(bingbot\|Bolt\|AdobeAIR\|Jasmine\|IceCat\|Skyfire\|Midori\|Maxthon\|Lynx\|Arora\|...` |
| 8 | 11.3x | 139,431 | 12,372 | `expressions_pcre_nested_repeat_ascii_000` | `ascii_prose` | `[oO][0-7]+(?:_[0-7]+)*` |
| 9 | 10.7x | 8,127 | 759 | `expressions_pcre_repeat_unicode_035` | `pattern_text` | `xref\r?\n?.*\r?\n?.*65535\sf` |
| 10 | 10.6x | 678,610 | 64,129 | `expressions_pcre_alternation_unicode_000` | `literal_dense` | `(Android 3\.\d\|Opera Tablet\|Tablet; .{1,100}Firefox/\|Android.{0,100}(?:Tab\|Pad))` |
| 11 | 10.6x | 8,274 | 782 | `expressions_pcre_alternation_unicode_014` | `pattern_text` | `; {0,2}([^;/]{1,100}) Build[/ ]Huawei(MT1-U06\|[A-Z]{1,50}\d+[^\);]{1,50})\)` |
| 12 | 10.1x | 6,752 | 666 | `expressions_pcre_alternation_ascii_002` | `pattern_text` | `(a\|\\97\|\\x61)(\\115\|\\x73)(s\|\\115\|\\x73)(e\|\\101\|\\x65)(r\|\\114\|\\x72)(t\|...` |
| 13 | 10.0x | 3,689 | 369 | `expressions_javascript_repeat_unicode_anchored_012` | `ascii_prose` | `\bObject\.keys\(\s*$` |
| 14 | 10.0x | 3,689 | 369 | `expressions_javascript_repeat_unicode_anchored_012` | `ascii_prose` | `\bObject\.values\(\s*$` |
| 15 | 9.9x | 409,824 | 41,332 | `expressions_pcre_alternation_ascii_007` | `a_run_65536` | `alpha[0-9]*\|a[0-9]+` |
| 16 | 9.5x | 113,585 | 12,016 | `expressions_rust_alternation_ascii_000` | `alternating` | `(?:\x0c\|\n-{3,}\n\|\n\* \* \*\n)` |
| 17 | 8.9x | 21,975 | 2,478 | `expressions_rust_nested_repeat_unicode_anchored_002` | `pattern_text` | `(?i)\b(?:Jalan\|Lorong\|Taman\|Bukit\|Kampung\|Tingkat\|Lintang\|Pesisir\|Persiaran\|...` |
| 18 | 8.4x | 5,858 | 695 | `expressions_pcre_alternation_ascii_002` | `pattern_text` | `(e\|\\x65\|\\101)(\\x76\|\\118)(a\|\\x61\|\\97)(l\|\\x6c\|\\108)(\(\|\\x28\|\\40)` |
| 19 | 8.3x | 7,663 | 920 | `expressions_pcre_repeat_unicode_026` | `pattern_text` | `\/Root.*\r?\n?.*startxref\r?\n?.*\r?\n?%%EOF` |
| 20 | 8.1x | 2,920 | 359 | `expressions_javascript_repeat_unicode_anchored_004` | `alternating` | `^\w* +(\w:) +([^ ]+)\s` |
| 21 | 8.0x | 5,927 | 737 | `expressions_pcre_alternation_unicode_014` | `pattern_text` | `; {0,2}(Xperia (?:A8\|Arc\|Acro\|Active\|Live with Walkman\|Mini\|Neo\|Play\|Pro\|Ray\|X\d+)[^;/]{0,50}) B...` |
| 22 | 8.0x | 51,452 | 6,400 | `expressions_pcre_repeat_ascii_001` | `newline_run` | `\r?\n(\t\| )+` |
| 23 | 8.0x | 2,894 | 361 | `expressions_python_nested_repeat_unicode_anchored_000` | `alternating` | `^(\w+)\s*=\s*(\w+(?:\.\w+)+)\s*$` |
| 24 | 8.0x | 2,905 | 364 | `expressions_python_repeat_unicode_anchored_004` | `alternating` | `^[ ]{0,3}(?P<key>[A-Za-z0-9_-]+):\s*(?P<value>.*)` |
| 25 | 7.9x | 51,959 | 6,555 | `expressions_pcre_repeat_ascii_000` | `zero_run` | `([-+]?0[xX][0-9a-fA-F]+N?)` |
| 26 | 7.9x | 230,710 | 29,261 | `expressions_rust_alternation_unicode_anchored_003` | `ascii_prose` | `(?i)\b(?:password\|secret\|token)\s*[:=]\s*["']?[^\s"';,]{4,}["']?` |
| 27 | 7.8x | 4,380 | 560 | `expressions_python_alternation_unicode_003` | `a_run_256` | `LEFT§=§6yz\|ab5§=§RIGHT` |
| 28 | 7.8x | 2,651 | 340 | `expressions_python_nested_repeat_unicode_anchored_003` | `alternating` | `\s*(?P<name>.+?)\s*=\s*(?P<module>[\w.]+)\s*(:\s*(?P<attr>[\w.]+))?\s*(?P<extras>\[.*\]...` |
| 29 | 7.8x | 499,830 | 64,268 | `expressions_python_repeat_ascii_000` | `newline_run` | `[\t ]+\n` |
| 30 | 7.5x | 3,101 | 413 | `expressions_python_nested_repeat_unicode_anchored_000` | `unicode_prose` | `^((?:(?:\[.*?\])\|(?:\(\S+\))?(?:\| \|sh\S*?\|\w+\S+[@:]\S+(?:\s+\S+)?\|\[\S+[@:][^\n]+...` |
| 31 | 7.4x | 92,148 | 12,372 | `expressions_python_alternation_ascii_anchored_001` | `ascii_prose` | `\b(or\|and)\b` |
| 32 | 7.4x | 91,380 | 12,372 | `expressions_pcre_alternation_ascii_anchored_006` | `ascii_prose` | `\b(and\|or)\b` |
| 33 | 7.4x | 161,642 | 21,972 | `expressions_python_nested_repeat_unicode_000` | `ascii_prose` | `(transfer\|move\|send)\s+(all\s+)?(funds\|money\|balance)\s+to` |
| 34 | 7.4x | 181,436 | 24,665 | `expressions_rust_alternation_ascii_000` | `alternating` | ` (=>\|eq\|in\|as\|\|\|\|[<>/+]) ` |
| 35 | 7.3x | 2,620 | 359 | `expressions_rust_repeat_unicode_anchored_000` | `alternating` | `^([A-Za-z_]\w*)\s*=` |

## Recommended Investigation Clusters for Batch 17

1. **Top 3 mega-losers (`#1` 65.5x, `#2` 27.9x, `#3` 20.3x — all >4M `Ir`):**
   - Inspect the exact generated `count` functions for these three patterns first (e.g. via a quick unit test calling `emit_regex` in `regexity_macros_impl`) rather than guessing which lowering they take.
   - `#1` is a top-level phone alternation where every branch requires `\d{3}`/`\d{4}`; `#2` requires `\d` on `unicode_prose` (which has no digits) yet spent 4.2M `Ir`; `#3` is `[+-]?\d*\.?\d+([eE]?[+-]?\d+)?[df]?\b` on `alternating` (`ab` repeated, zero digits!) yet spent 4.5M `Ir`! All three are almost certainly missing a fast `\d` required-class presence guard or running an unguarded NFA/lazy-DFA scan.
2. **Short `pattern_text` cold-init cluster (`#4`, `#6`, `#9`, `#11`, `#12`, `#17`, `#18`, `#19`, `#21`):**
   - ~6k–22k `Ir` vs ~600–2.4k `Ir` on tiny `pattern_text` inputs — almost certainly `OnceLock` initialization of heavy prefilters/scanners (`LiteralSet`, `Substring`, `RangeScanner`) before checking a cheap inline byte/short-haystack fast path.
3. **Dense ASCII/alternation scanning cluster (`#5`, `#7`, `#8`, `#10`, `#15`, `#16`, `#22`, `#25`, `#29`, `#31`, `#32`, `#34`):**
   - `#8` (`[oO][0-7]+(?:_[0-7]+)*`), `#15` (`alpha[0-9]*|a[0-9]+` on `a_run_65536`), `#22`/`#29` (`\r?\n(\t| )+` & `[\t ]+\n` on `newline_run`), `#25` (`([-+]?0[xX][0-9a-fA-F]+N?)` on `zero_run`), `#31`/`#32` (`\b(or|and)\b` on `ascii_prose`), `#5`/`#7` (>64-literal alternations needing lazy/length-gated DFA).
4. **Anchored/end-anchored `alternating` / `ascii_prose` cluster (`#13`, `#14`, `#20`, `#23`, `#24`, `#28`, `#35`):**
   - `\bObject\.(keys|values)\(\s*$` (`3.7k vs 369`), `^\w* +(\w:) +([^ ]+)\s` (`2.9k vs 359`), `^(\w+)\s*=\s*...$` (`2.9k vs 361`), `^[ ]{0,3}(?P<key>...):` (`2.9k vs 364`), `^([A-Za-z_]\w*)\s*=` (`2.6k vs 359`) — likely `OnceLock` or unspecialized anchored prefix/suffix guards.
