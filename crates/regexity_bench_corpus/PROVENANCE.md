# Fixture provenance

Everything under `fixtures/` in this crate is copied, unmodified except where
noted, from [BurntSushi/rebar][rebar] at the pinned revision
`463d00f31887e84c38467805b9e3122c314b9521`, specifically from its
`benchmarks/definitions/curated/*.toml`, `benchmarks/regexes/`, and
`benchmarks/haystacks/` trees. Rebar's own code and original material are
dedicated to the public domain under [The Unlicense][unlicense]. That license
does **not** relicense third-party source code, data, or patterns copied into
its corpus; those retain the terms listed below.

`fixtures/manifest.rs` records the benchmark names, models, flags, transforms,
and expected answers selected from those historical definitions. Active
benchmark code does not depend on rebar or use its data format.

`build.rs` reads these fixtures at *build* time only. None of these bytes ship
in the published `regexity` crate; this crate is `publish = false` and reached
only via `[dev-dependencies]`.

## What is, and is not, included

The source corpus defines compile-time, runtime, and dynamic per-pattern
models. This crate contains the 35 runtime-comparable cases with one statically
known pattern. Compile-only, multi-pattern, and dynamic per-line cases are not
included.

Only the byte ranges each of the 35 cases actually reads are checked in where
that is smaller than the source file; where a case scans a whole file (most of
them), the whole file is checked in, unmodified. No haystack or pattern that no
case reads has been copied here at all -- this is a subset of the ~125 MB
`benchmarks/` tree at that revision, not a mirror of it.

## Haystacks (`fixtures/haystacks/`)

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

## Regex pattern sources (`fixtures/regexes/`)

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
for this crate, not copied from any upstream project. They are a small C ABI
wrapper around Google's [RE2][re2] C++ library, needed because no maintained,
lightweight Rust binding to RE2 exists on crates.io: the one published crate
(`re2`/`re2-sys`, from `cosmicexplorer/spack-rs`) exists to demonstrate the
`spack-rs` build tool, pulls in the Spack HPC package manager and a large
dependency tree, and fails to build in this environment outright. Writing a
narrow, purpose-built shim mirrors what [`rebar`][rebar] itself does for its
own RE2 benchmark arm (`rebar`'s `engines/re2/main.cpp`).

The shim links against the system's RE2 and Abseil C++ libraries (headers
required only at build time; see `Cargo.toml` and `build.rs` for the exact
requirements and the graceful-degradation behavior when they are absent). RE2
itself is licensed under the [BSD 3-Clause License][re2-license]; this shim
does not embed or redistribute any RE2 source, so no RE2 license text needs to
travel with this crate.

[re2]: https://github.com/google/re2
[re2-license]: https://github.com/google/re2/blob/main/LICENSE
