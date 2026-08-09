# Fixture provenance

The original corpus workloads come from [BurntSushi/rebar][rebar] at the pinned revision
`463d00f31887e84c38467805b9e3122c314b9521`, specifically from its
`benchmarks/definitions/curated/*.toml`, `benchmarks/regexes/`, and
`benchmarks/haystacks/` trees. Rebar's own code and original material are
dedicated to the public domain under [The Unlicense][unlicense]. That license
does **not** relicense third-party source code, data, or patterns copied into
its corpus; those retain the terms listed below.

`workloads.rs` contains the fixed benchmark names, models, patterns, flags,
comparison arms, and expected answers. The matchers use ordinary `regex!` calls.
`inputs/` contains the exact effective UTF-8 inputs, after the original
line slicing and replacement of invalid UTF-8.
Benchmark builds read these files directly. No download or corpus generator runs.

## What is, and is not, included

The source corpus defines compile-time, runtime, and dynamic per-pattern
models. The fixed suite contains 45 runtime workloads with one statically known pattern.
The original 35 cases come from the source corpus.
Ten additional cases exercise end-anchored and candidate-dense misses.
Their synthetic inputs repeat `a` or `Ideos`.
Compile-only, multi-pattern, and dynamic per-line cases are not included.

The 24 input files are shared by cases that read identical bytes.
The original pattern-source files and manifest are not needed.

| Effective input | Original source or construction |
|---|---|
| `inputs/haystack_0.txt` | English sampled subtitles |
| `inputs/haystack_1.txt` | Russian sampled subtitles |
| `inputs/haystack_2.txt` | Chinese sampled subtitles |
| `inputs/haystack_3.txt` | Rust source, lines 190,000 through 199,999 |
| `inputs/haystack_4.txt` | CPython snapshot, with invalid UTF-8 replaced |
| `inputs/haystack_5.txt` | Veryl source |
| `inputs/haystack_6.txt`, `inputs/haystack_7.txt` | Inline Cloudflare trigger strings |
| `inputs/haystack_8.txt` | Cloudflare trigger file |
| `inputs/haystack_9.txt` | UnicodeData 15.0.0 |
| `inputs/haystack_10.txt` | English subtitles, first 2,500 lines |
| `inputs/haystack_11.txt` | Russian subtitles, first 2,500 lines |
| `inputs/haystack_12.txt` | English subtitles, first 5,000 lines |
| `inputs/haystack_13.txt` | Russian subtitles, first 5,000 lines |
| `inputs/haystack_14.txt` | Rust source excerpt |
| `inputs/haystack_15.txt` | Unstructured log |
| `inputs/haystack_16.txt` | English medium subtitles |
| `inputs/haystack_17.txt` through `inputs/haystack_19.txt` | `A` repeated 100, 200, or 1,000 times |
| `inputs/haystack_20.txt` through `inputs/haystack_22.txt` | `a` repeated 256, 4,096, or 65,536 times |
| `inputs/haystack_23.txt` | `Ideos` repeated 1,638 times |

## Original input sources

| Path | Origin | License / terms |
|---|---|---|
| `opensubtitles/{en,ru,zh}-sampled.txt` | Derived from the [OpenSubtitles-v2018][opensubtitles] corpus. The retained upstream note says the exact derivation was lost, but was probably size-based truncation. | **License not established.** The current [Helsinki-NLP dataset card][opensubtitles-card] labels the OpenSubtitles license `unknown`; provenance is not permission to redistribute. |
| `opensubtitles/en-medium.txt` | Same OpenSubtitles derivation, a shorter truncation. | **License not established**, as above. |
| `rust-src-tools-3b0d4813.txt` | An excerpt of the Rust project's own source tree at commit `3b0d4813`. | Rust: dual MIT / Apache-2.0. |
| `wild/cpython-226484e4.py` | A concatenated CPython source snapshot at commit `226484e4`; it begins with `Doc/conf.py` and contains source from across the tree. | CPython: [Python Software Foundation License][psfl]. Copyright © 2001-2023 Python Software Foundation; all rights reserved. |
| `wild/parol-veryl.vl` | A [veryl][veryl] hardware-description-language source file, from the `parol`/`veryl` projects rebar's `05-lexer-veryl.toml` cites. | veryl: MIT (per the veryl project). |
| `cloud-flare-redos.txt` | A synthetic trigger string built for the analysis in the appendix of [Cloudflare's 2019 outage postmortem][cloudflare-redos]. | Rebar original; Unlicense. |
| `wild/UnicodeData-15.0.0.txt` | The Unicode Character Database's `UnicodeData.txt`, version 15.0.0. | © Unicode, Inc.; distributed under the [Unicode data files license][unicode-license], which permits use, copying and distribution with attribution. |
| `wild/unstructured-to-json.log` | A sample log file matching the shape the `11-unstructured-to-json.toml` benchmark's pattern was extracted to parse. | Rebar original; Unlicense. |

## Original pattern sources

| Path | Origin | License / terms |
|---|---|---|
| `wild/date.txt` | The `DATES_PATTERN` from the [`datefinder`][datefinder] Python project, with capture-group names and verbose-mode whitespace removed. | `datefinder`: Apache-2.0. |
| `dictionary/english/length-15.txt` | 15-character English words, one per line, from rebar's dictionary word lists. | Upstream describes the list as SCOWL-derived; consult [SCOWL licensing][scowl-license]. |
| `wild/parol-veryl.txt` | The `veryl` lexer's token-pattern list, extracted by rebar's author from the `parol`/`veryl` projects at the maintainers' request (see `04-lexer-veryl.toml`'s own analysis). | veryl/parol: MIT. |
| `wild/noseyparker.txt` | Secret-scanning regex rules from the [noseyparker][noseyparker] project. | noseyparker: Apache-2.0. |
| `wild/ucd-parse.txt` | The `UnicodeData.txt` line-parsing regex from the [`ucd-generate`][ucd-generate] project's `ucd-parse` crate. | `ucd-generate`: dual MIT / Unlicense. |
| `wild/unstructured-to-json.txt` | A log-token-extraction pattern rebar's author found in the wild (see `11-unstructured-to-json.toml`'s analysis for its origin). | Original license not established. |

[rebar]: https://github.com/BurntSushi/rebar
[unlicense]: https://github.com/BurntSushi/rebar/blob/463d00f31887e84c38467805b9e3122c314b9521/UNLICENSE
[opensubtitles]: https://opus.nlpl.eu/OpenSubtitles-v2018.php
[opensubtitles-card]: https://huggingface.co/datasets/Helsinki-NLP/open_subtitles
[psfl]: https://docs.python.org/3/license.html
[veryl]: https://github.com/veryl-lang/veryl
[cloudflare-redos]: https://blog.cloudflare.com/details-of-the-cloudflare-outage-on-july-2-2019/
[unicode-license]: https://www.unicode.org/license.txt
[datefinder]: https://github.com/akoumjian/datefinder
[noseyparker]: https://github.com/praetorian-inc/noseyparker
[ucd-generate]: https://github.com/BurntSushi/ucd-generate
[scowl-license]: https://wordlist.aspell.net/scowl-readme/

## Comparison-engine shim (`re2_shim/`)

`re2_shim/re2_shim.h` and `re2_shim/re2_shim.cpp` are original code written
for the benchmarks, not copied from any upstream project. They are a small C ABI
wrapper around Google's [RE2][re2] C++ library, needed because no maintained,
lightweight Rust binding to RE2 exists on crates.io: the one published crate
(`re2`/`re2-sys`, from `cosmicexplorer/spack-rs`) exists to demonstrate the
`spack-rs` build tool, pulls in the Spack HPC package manager and a large
dependency tree, and fails to build in this environment outright. Writing a
narrow, purpose-built shim mirrors what [`rebar`][rebar] itself does for its
own RE2 benchmark arm (`rebar`'s `engines/re2/main.cpp`).

The shim links against the system's RE2 and Abseil C++ libraries (headers
required only when the `bench-re2` feature is enabled).
`crates/regexity/build.rs` compiles only this native shim. It generates no Rust.
If compilation fails, RE2 comparisons report the unavailable engine. RE2
itself is licensed under the [BSD 3-Clause License][re2-license]; this shim
does not embed or redistribute any RE2 source, so no RE2 license text needs to
travel with the shim.

[re2]: https://github.com/google/re2
[re2-license]: https://github.com/google/re2/blob/main/LICENSE
