# Performance catch-up with the regex crate

This file lists every benchmark case where Regexity executes more instructions than the `regex` crate. The goal is to make Regexity use fewer instructions than `regex` in every case. Each fix must be a general optimization. Do not add code that recognizes one particular pattern.

## Source of the data

The numbers come from the stopped full baseline run `optimized-full-ir-2026-11-29`. That run completed 87 of the 635 benchmark targets before it was stopped. This list uses the 64 completed expression targets. They hold 1,489 patterns and 19,357 paired cases. Regexity is slower in 2,894 cases, which is 15.0%. These cases come from 764 patterns.

Each number is a Callgrind instruction count (Ir) for one call. The Regexity side calls `count` on a matcher that `regexity::regex!` compiled with `dialect = Rust`. The `regex` side calls `regex::Regex::find_iter(text).count()` on the same pattern text. The benchmark harness checks that both sides return the same count. Construction of the `regex` matcher and its cache warm-up happen in setup, so they are not counted.

The patterns come from open-source projects. The target name tells you the regex engine of the project that the pattern came from, for example `dotnet` or `go`. It does not change how the pattern is compiled here. Patterns longer than 160 characters are cut and end with `…`. The ID column gives the `id` field of the entry in `crates/regexity/benches/expressions/<target>.rs`.

## Inputs

| Input | Text | Slower cases |
|---|---|---|
| `empty` | the empty string | 103 of 1,489 |
| `pattern_text` | the pattern's own source text, at most 65,536 bytes | 386 of 1,489 |
| `ascii_prose` | an 80-byte English log line, repeated 256 times | 274 of 1,489 |
| `unicode_prose` | a line of Cyrillic, CJK, Greek and accented Latin text, repeated 256 times | 210 of 1,489 |
| `a_run_256` | 256 `a` bytes | 190 of 1,489 |
| `a_run_4096` | 4,096 `a` bytes | 238 of 1,489 |
| `a_run_65536` | 65,536 `a` bytes | 216 of 1,489 |
| `zero_run` | 8,192 `0` bytes | 235 of 1,489 |
| `space_run` | 8,192 space bytes | 164 of 1,489 |
| `newline_run` | 8,192 newline bytes | 144 of 1,489 |
| `alternating` | `ab01_- ` repeated 4,096 times | 152 of 1,489 |
| `literal_sparse` | 4,096 `x` bytes, the pattern's longest literal, then 4,096 `y` bytes | 282 of 1,489 |
| `literal_dense` | the pattern's longest literal, repeated to about 8,192 bytes | 300 of 1,489 |

## Summary by size of the loss

| Regexity instructions ÷ regex instructions | Cases |
|---|---|
| more than 1× and at most 1.01× | 26 |
| more than 1.01× and at most 1.1× | 167 |
| more than 1.1× and at most 1.5× | 658 |
| more than 1.5× and at most 2× | 664 |
| more than 2× and at most 5× | 827 |
| more than 5× and at most 10× | 200 |
| more than 10× and at most 100× | 316 |
| more than 100× | 36 |

## Cases, worst first

The Ratio column is Regexity instructions divided by `regex` instructions. Status is `Open` until a re-measurement shows that Regexity uses fewer instructions than `regex`.

| # | Ratio | Regexity Ir | regex Ir | Input | Pattern | Target | ID | Status |
|---:|---:|---:|---:|---|---|---|---|---|
| 1 | 55,197× | 18,215,040 | 330 | `space_run` | `^\s\S{6}\s(?<codec>[\w\|-]+)\s+.+$` | `dotnet_repeat_unicode_anchored_002` | `8c7c9a77e7147eb0` | Open |
| 2 | 46,959× | 42,169,431 | 898 | `ascii_prose` | `^(?:\[(?<subgroup>.+?)\][-_. ]?)?(?<title>.+?)(?:(?:_\|-\|\s\|\.)+(?:e\|ep)(?<absoluteepisode>(\d{3}\|\d{4})(\.\d{1,2})?))+[-_. ].*?(?<hash>[(\[]\w{8}[)\]])?$` | `dotnet_nested_repeat_unicode_anchored_001` | `c8d149fdabb92c22` | Open |
| 3 | 46,751× | 41,982,287 | 898 | `ascii_prose` | `^(?:\[(?<subgroup>.+?)\][-_. ]?)?(?<title>.+?)(?:(?:_\|-\|\s\|\.)+(?:e\|ep)(?<absoluteepisode>\d{2,4}(\.\d{1,2})?))+[-_. ].*?(?<hash>[(\[]\w{8}[)\]])?$` | `dotnet_nested_repeat_unicode_anchored_001` | `3fc07b9b38d87820` | Open |
| 4 | 33,844× | 30,831,679 | 911 | `unicode_prose` | `^(?:\[(?<subgroup>.+?)\][-_. ]?)?(?<title>.+?)(?:(?:_\|-\|\s\|\.)+(?:e\|ep)(?<absoluteepisode>(\d{3}\|\d{4})(\.\d{1,2})?))+[-_. ].*?(?<hash>[(\[]\w{8}[)\]])?$` | `dotnet_nested_repeat_unicode_anchored_001` | `c8d149fdabb92c22` | Open |
| 5 | 33,692× | 30,693,104 | 911 | `unicode_prose` | `^(?:\[(?<subgroup>.+?)\][-_. ]?)?(?<title>.+?)(?:(?:_\|-\|\s\|\.)+(?:e\|ep)(?<absoluteepisode>\d{2,4}(\.\d{1,2})?))+[-_. ].*?(?<hash>[(\[]\w{8}[)\]])?$` | `dotnet_nested_repeat_unicode_anchored_001` | `3fc07b9b38d87820` | Open |
| 6 | 1,071× | 3,052,351 | 2,849 | `literal_dense` | `(?i)(?:git\+)?(?:https?\|ftps?\|ssh\|git\|s3\|gs)://` | `go_alternation_unicode_001` | `c63e2e956dd54b60` | Open |
| 7 | 506× | 768,588 | 1,519 | `pattern_text` | `^(?:\[(?<subgroup>.+?)\][-_. ]?)?(?<title>.+?)(?:(?:_\|-\|\s\|\.)+(?:e\|ep)(?<absoluteepisode>(\d{3}\|\d{4})(\.\d{1,2})?))+[-_. ].*?(?<hash>[(\[]\w{8}[)\]])?$` | `dotnet_nested_repeat_unicode_anchored_001` | `c8d149fdabb92c22` | Open |
| 8 | 482× | 245,262,980 | 508,838 | `a_run_65536` | `\b[\w']*\b` | `dotnet_repeat_unicode_anchored_004` | `a5abedb3ec3b7de3` | Open |
| 9 | 479× | 729,147 | 1,521 | `pattern_text` | `^(?:\[(?<subgroup>.+?)\][-_. ]?)?(?<title>.+?)(?:(?:_\|-\|\s\|\.)+(?:e\|ep)(?<absoluteepisode>\d{2,4}(\.\d{1,2})?))+[-_. ].*?(?<hash>[(\[]\w{8}[)\]])?$` | `dotnet_nested_repeat_unicode_anchored_001` | `3fc07b9b38d87820` | Open |
| 10 | 477× | 30,674,248 | 64,371 | `literal_dense` | `\b[\w']*\b` | `dotnet_repeat_unicode_anchored_004` | `a5abedb3ec3b7de3` | Open |
| 11 | 476× | 30,681,732 | 64,422 | `zero_run` | `\b[\w']*\b` | `dotnet_repeat_unicode_anchored_004` | `a5abedb3ec3b7de3` | Open |
| 12 | 476× | 30,700,442 | 64,485 | `literal_sparse` | `\b[\w']*\b` | `dotnet_repeat_unicode_anchored_004` | `a5abedb3ec3b7de3` | Open |
| 13 | 470× | 15,354,500 | 32,678 | `a_run_4096` | `\b[\w']*\b` | `dotnet_repeat_unicode_anchored_004` | `a5abedb3ec3b7de3` | Open |
| 14 | 441× | 28,138,125 | 63,830 | `literal_dense` | `^(?:\[(?<subgroup>.+?)\][-_. ]?)?(?<title>.+?)(?:(?:_\|-\|\s\|\.)+(?:e\|ep)(?<absoluteepisode>(\d{3}\|\d{4})(\.\d{1,2})?))+[-_. ].*?(?<hash>[(\[]\w{8}[)\]])?$` | `dotnet_nested_repeat_unicode_anchored_001` | `c8d149fdabb92c22` | Open |
| 15 | 441× | 28,196,912 | 63,986 | `literal_sparse` | `^(?:\[(?<subgroup>.+?)\][-_. ]?)?(?<title>.+?)(?:(?:_\|-\|\s\|\.)+(?:e\|ep)(?<absoluteepisode>(\d{3}\|\d{4})(\.\d{1,2})?))+[-_. ].*?(?<hash>[(\[]\w{8}[)\]])?$` | `dotnet_nested_repeat_unicode_anchored_001` | `c8d149fdabb92c22` | Open |
| 16 | 438× | 97,424,100 | 222,526 | `alternating` | `(?i)(?:^\|[^\w:.])(\d+[ \t]+(?:failed\|failures?\|errors?\|warnings?\|problems?))\b` | `go_alternation_unicode_anchored_003` | `f1361f988f22f0c0` | Open |
| 17 | 438× | 27,926,199 | 63,830 | `literal_dense` | `^(?:\[(?<subgroup>.+?)\][-_. ]?)?(?<title>.+?)(?:(?:_\|-\|\s\|\.)+(?:e\|ep)(?<absoluteepisode>\d{2,4}(\.\d{1,2})?))+[-_. ].*?(?<hash>[(\[]\w{8}[)\]])?$` | `dotnet_nested_repeat_unicode_anchored_001` | `3fc07b9b38d87820` | Open |
| 18 | 437× | 27,984,578 | 63,986 | `literal_sparse` | `^(?:\[(?<subgroup>.+?)\][-_. ]?)?(?<title>.+?)(?:(?:_\|-\|\s\|\.)+(?:e\|ep)(?<absoluteepisode>\d{2,4}(\.\d{1,2})?))+[-_. ].*?(?<hash>[(\[]\w{8}[)\]])?$` | `dotnet_nested_repeat_unicode_anchored_001` | `3fc07b9b38d87820` | Open |
| 19 | 331× | 49,372,605 | 149,118 | `ascii_prose` | `(?i)(?:^\|[^\w:.])(\d+[ \t]+(?:failed\|failures?\|errors?\|warnings?\|problems?))\b` | `go_alternation_unicode_anchored_003` | `f1361f988f22f0c0` | Open |
| 20 | 276× | 17,597,538 | 63,807 | `newline_run` | `\b[\w']*\b` | `dotnet_repeat_unicode_anchored_004` | `a5abedb3ec3b7de3` | Open |
| 21 | 276× | 17,597,538 | 63,807 | `space_run` | `\b[\w']*\b` | `dotnet_repeat_unicode_anchored_004` | `a5abedb3ec3b7de3` | Open |
| 22 | 227× | 33,796,282 | 149,118 | `ascii_prose` | `(?i)\b\S+\.(?:rpp\|lua\|ini\|cfg\|conf)\b` | `go_alternation_unicode_anchored_002` | `70c829444e66c4ec` | Open |
| 23 | 154× | 231,836 | 1,504 | `literal_sparse` | `\b(?:CUI\|CIF)\s*[:#]?\s*(?:RO)?\d{2,10}\b` | `go_alternation_unicode_anchored_003` | `d8f19cbbd7f51497` | Open |
| 24 | 136× | 8,717,887 | 63,868 | `literal_dense` | `\b[A-Z][A-Z0-9_]*(?:API[_-]?KEY\|ACCESS[_-]?KEY\|PRIVATE[_-]?KEY\|SECRET\|TOKEN\|PASSWORD\|PASSWD\|PWD)[A-Z0-9_]*\b` | `go_alternation_ascii_anchored_001` | `d78c5c30e10e2eeb` | Open |
| 25 | 134× | 393,274 | 2,928 | `space_run` | `bytes ([0-9]+)-([0-9]+)/([0-9]+\|\\*)` | `go_alternation_ascii_000` | `db50b366dfd87bee` | Open |
| 26 | 124× | 3,688,124 | 29,785 | `ascii_prose` | `(?i)\b(?:token\|password\|secret\|credential\|authorization)\s*[=:]\s*\S+` | `go_alternation_unicode_anchored_003` | `9152023c7c4e614f` | Open |
| 27 | 124× | 76,111 | 616 | `pattern_text` | `(?i)\b\S+\.(?:rpp\|lua\|ini\|cfg\|conf)\b` | `go_alternation_unicode_anchored_002` | `70c829444e66c4ec` | Open |
| 28 | 117× | 67,341 | 575 | `pattern_text` | `\b[a-zA-Z0-9]([a-zA-Z0-9._%-]*[a-zA-Z0-9])?@[a-zA-Z0-9]([a-zA-Z0-9.-]*[a-zA-Z0-9])?\.[a-zA-Z]{2,}\b` | `dotnet_nested_repeat_ascii_anchored_000` | `a258b08140ab6ba3` | Open |
| 29 | 114× | 6,346,763 | 55,863 | `a_run_65536` | `\b(espa[ñn]ol\|spanish\|castellano\|spa)\b` | `dotnet_alternation_unicode_anchored_001` | `e40bff71591b2dc0` | Open |
| 30 | 111× | 8,224,555 | 74,000 | `a_run_65536` | `active\|pending` | `go_alternation_ascii_000` | `41d122553d4167e0` | Open |
| 31 | 110× | 1,192,882 | 10,844 | `literal_sparse` | `(?i)\byesterday(?:[\s,]+(?:at){0,1}\s*\|[\s,]*\|$)` | `dotnet_alternation_unicode_anchored_001` | `43cf82c3d90a1968` | Open |
| 32 | 110× | 16,341,570 | 149,118 | `ascii_prose` | `(?i)(?:\b(?:analysis\|commentary\|final\|assistant\|user)\s+to\s*=\s*(?:functions\.[a-z0-9_-]+\|[a-z_]+)\|\bto\s*=\s*(?:functions\.[a-z0-9_-]+\|analysis\|commentary\|fin` … | `go_alternation_unicode_anchored_004` | `e5f4e9cbb1af0f8c` | Open |
| 33 | 106× | 788,129 | 7,444 | `space_run` | ` ^if \| if  ` | `go_alternation_ascii_anchored_001` | `ef2d7e7e46dce06f` | Open |
| 34 | 106× | 6,764,878 | 64,060 | `literal_dense` | `(?:sk-[a-zA-Z0-9_\-\^=]{20,}\|api-key-[a-zA-Z0-9_\-]{16,}\|AIza[0-9A-Za-z\-_]{35}\|ghp_[0-9A-Za-z]{36}\|github_pat_[0-9A-Za-z_]{22,}\|glpat-[0-9A-Za-z\-_]{20,}\|hf_[0` … | `go_alternation_unicode_002` | `b948e1fabe592ff6` | Open |
| 35 | 105× | 513,835 | 4,880 | `a_run_4096` | `active\|pending` | `go_alternation_ascii_000` | `41d122553d4167e0` | Open |
| 36 | 101× | 6,470,886 | 63,826 | `literal_dense` | `(?i)(?:\b(?:analysis\|commentary\|final\|assistant\|user)\s+to\s*=\s*(?:functions\.[a-z0-9_-]+\|[a-z_]+)\|\bto\s*=\s*(?:functions\.[a-z0-9_-]+\|analysis\|commentary\|fin` … | `go_alternation_unicode_anchored_004` | `e5f4e9cbb1af0f8c` | Open |
| 37 | 98.6× | 396,683 | 4,023 | `a_run_4096` | `\b(espa[ñn]ol\|spanish\|castellano\|spa)\b` | `dotnet_alternation_unicode_anchored_001` | `e40bff71591b2dc0` | Open |
| 38 | 95.5× | 39,629 | 415 | `ascii_prose` | `/embed/([^/]+)$` | `dotnet_repeat_unicode_anchored_004` | `444286fa155c278f` | Open |
| 39 | 94.9× | 48,208,394 | 508,222 | `a_run_65536` | `(?i)(password\|passwd\|pwd\|secret\|token\|api[_-]?key\|db[_-]?cred)` | `go_alternation_unicode_000` | `9ffd7124a5450da5` | Open |
| 40 | 94.3× | 309,814,170 | 3,285,328 | `alternating` | `\b[\w']*\b` | `dotnet_repeat_unicode_anchored_004` | `a5abedb3ec3b7de3` | Open |
| 41 | 93.9× | 3,011,594 | 32,062 | `a_run_4096` | `(?i)(password\|passwd\|pwd\|secret\|token\|api[_-]?key\|db[_-]?cred)` | `go_alternation_unicode_000` | `9ffd7124a5450da5` | Open |
| 42 | 93.5× | 20,796,055 | 222,526 | `alternating` | `(?is)\s+(?:LANGUAGE\|AS\|SET\|SECURITY\|STABLE\|IMMUTABLE\|VOLATILE\|STRICT\|PARALLEL\|COST\|ROWS\|WINDOW\|LEAKPROOF\|CALLED\|RETURNS)\b` | `go_alternation_unicode_anchored_003` | `a7b16cd7398b8379` | Open |
| 43 | 92.2× | 13,746,993 | 149,118 | `ascii_prose` | `\d+[\.:/]\d+` | `dotnet_repeat_unicode_001` | `497f7e4418b26022` | Open |
| 44 | 90.2× | 13,453,164 | 149,118 | `ascii_prose` | `(?is)\s+(?:LANGUAGE\|AS\|SET\|SECURITY\|STABLE\|IMMUTABLE\|VOLATILE\|STRICT\|PARALLEL\|COST\|ROWS\|WINDOW\|LEAKPROOF\|CALLED\|RETURNS)\b` | `go_alternation_unicode_anchored_003` | `a7b16cd7398b8379` | Open |
| 45 | 88.1× | 267,028,634 | 3,032,082 | `ascii_prose` | `\b[\w']*\b` | `dotnet_repeat_unicode_anchored_004` | `a5abedb3ec3b7de3` | Open |
| 46 | 86.9× | 19,335,848 | 222,526 | `alternating` | `(?i)(?:\b(?:analysis\|commentary\|final\|assistant\|user)\s+to\s*=\s*(?:functions\.[a-z0-9_-]+\|[a-z_]+)\|\bto\s*=\s*(?:functions\.[a-z0-9_-]+\|analysis\|commentary\|fin` … | `go_alternation_unicode_anchored_004` | `e5f4e9cbb1af0f8c` | Open |
| 47 | 85.9× | 625,303 | 7,279 | `literal_dense` | `(?:(?:TV-)\|(?:ТВ-))(\d+)` | `dotnet_alternation_unicode_000` | `42682475e8dcc495` | Open |
| 48 | 81.1× | 186,794 | 2,302 | `a_run_256` | `(?i)(password\|passwd\|pwd\|secret\|token\|api[_-]?key\|db[_-]?cred)` | `go_alternation_unicode_000` | `9ffd7124a5450da5` | Open |
| 49 | 77.5× | 2,604,200 | 33,581 | `literal_sparse` | `Global(.*)EndGlobal` | `dotnet_repeat_unicode_004` | `1c31a1ab1c103499` | Open |
| 50 | 74.0× | 226,858 | 3,065 | `literal_sparse` | `\bLT(\d{9}\|\d{12})\b` | `go_alternation_unicode_anchored_002` | `a380fa12ef962366` | Open |
| 51 | 70.3× | 15,723,154 | 223,649 | `alternating` | `^\s*\|[\s-]*$` | `dotnet_alternation_unicode_anchored_002` | `42fa38e9243d3f66` | Open |
| 52 | 69.6× | 10,452,370 | 150,241 | `ascii_prose` | `^\s*\|[\s-]*$` | `dotnet_alternation_unicode_anchored_002` | `42fa38e9243d3f66` | Open |
| 53 | 69.5× | 35,392,221 | 509,345 | `a_run_65536` | `^\s*\|[\s-]*$` | `dotnet_alternation_unicode_anchored_002` | `42fa38e9243d3f66` | Open |
| 54 | 68.2× | 4,429,161 | 64,952 | `literal_sparse` | `^\s*\|[\s-]*$` | `dotnet_alternation_unicode_anchored_002` | `42fa38e9243d3f66` | Open |
| 55 | 68.2× | 4,425,381 | 64,897 | `literal_dense` | `^\s*\|[\s-]*$` | `dotnet_alternation_unicode_anchored_002` | `42fa38e9243d3f66` | Open |
| 56 | 68.2× | 4,426,461 | 64,929 | `zero_run` | `^\s*\|[\s-]*$` | `dotnet_alternation_unicode_anchored_002` | `42fa38e9243d3f66` | Open |
| 57 | 66.7× | 2,214,621 | 33,185 | `a_run_4096` | `^\s*\|[\s-]*$` | `dotnet_alternation_unicode_anchored_002` | `42fa38e9243d3f66` | Open |
| 58 | 62.0× | 20,579 | 332 | `a_run_65536` | `/documents/(?<documentIndex>\d*)/sentences/(?<sentenceIndex>\d*)/assessments/(?<assessmentIndex>\d*)$` | `dotnet_repeat_unicode_anchored_004` | `226f24c28167a5c0` | Open |
| 59 | 61.5× | 55,105 | 896 | `unicode_prose` | `^(?<title>.+?)[-_. ]+(?<airday>[1-2]\d\|3[01]\|[1-9])(?:th\|st\|rd)[-_. ](?<shortairmonth>jan\|feb\|mar\|apr\|may\|jun\|jul\|aug\|sep\|oct\|nov\|dec)[-_. ](?<airyear>19[4-9]\d` … | `dotnet_alternation_unicode_anchored_000` | `67f606e18f5e1d83` | Open |
| 60 | 59.0× | 8,918,315 | 151,102 | `unicode_prose` | `\d+[\.:/]\d+` | `dotnet_repeat_unicode_001` | `497f7e4418b26022` | Open |
| 61 | 55.4× | 31,019 | 560 | `a_run_256` | `active\|pending` | `go_alternation_ascii_000` | `41d122553d4167e0` | Open |
| 62 | 54.3× | 3,466,088 | 63,850 | `literal_dense` | `\b[A-Z][A-Z0-9]{2,}(?:_[A-Z0-9]+)*\b` | `go_nested_repeat_ascii_anchored_001` | `71e6c65ba3730f8d` | Open |
| 63 | 53.0× | 394,270 | 7,437 | `literal_dense` | ` ^if \| if  ` | `go_alternation_ascii_anchored_001` | `ef2d7e7e46dce06f` | Open |
| 64 | 50.7× | 7,718,542 | 152,225 | `unicode_prose` | `^\s*\|[\s-]*$` | `dotnet_alternation_unicode_anchored_002` | `42fa38e9243d3f66` | Open |
| 65 | 50.2× | 543,192 | 10,814 | `literal_sparse` | `(?i)\b((xvid\|[hx]\.?26[45]))\b` | `go_alternation_ascii_anchored_000` | `8fb89032a90976ed` | Open |
| 66 | 47.5× | 41,953 | 883 | `ascii_prose` | `^(.*)(\.png\|\.jpg)$` | `go_alternation_unicode_anchored_000` | `095f46dfbe40576f` | Open |
| 67 | 47.2× | 41,966 | 889 | `unicode_prose` | `^(.*)(\.png\|\.jpg)$` | `go_alternation_unicode_anchored_000` | `095f46dfbe40576f` | Open |
| 68 | 47.0× | 5,193,120 | 110,600 | `literal_dense` | `Global(.*)EndGlobal` | `dotnet_repeat_unicode_004` | `1c31a1ab1c103499` | Open |
| 69 | 46.6× | 6,951,645 | 149,118 | `ascii_prose` | `(?i)(?:^\|\s)(?:/users/\|/home/\|/private/\|/tmp/\|~/)\S+` | `go_alternation_unicode_anchored_003` | `9d543809b988c03b` | Open |
| 70 | 43.9× | 50,750 | 1,155 | `pattern_text` | `\b[A-Z][A-Z0-9_]*(?:API[_-]?KEY\|ACCESS[_-]?KEY\|PRIVATE[_-]?KEY\|SECRET\|TOKEN\|PASSWORD\|PASSWD\|PWD)[A-Z0-9_]*\b` | `go_alternation_ascii_anchored_001` | `d78c5c30e10e2eeb` | Open |
| 71 | 43.3× | 275,687 | 6,369 | `unicode_prose` | `(?i)(?:git\+)?(?:https?\|ftps?\|ssh\|git\|s3\|gs)://` | `go_alternation_unicode_001` | `c63e2e956dd54b60` | Open |
| 72 | 43.2× | 793,117 | 18,357 | `alternating` | `\b(?:19\|20\|21)\d{2}\b` | `dotnet_alternation_unicode_anchored_001` | `79088155b7a24482` | Open |
| 73 | 41.6× | 172,152 | 4,142 | `newline_run` | `(--\|#\|\\\|mysqldump\|SHOW CREATE)[^\n]*\n` | `go_alternation_unicode_000` | `e6f57c9bfa93daa8` | Open |
| 74 | 41.2× | 141,021 | 3,425 | `a_run_256` | `^\s*\|[\s-]*$` | `dotnet_alternation_unicode_anchored_002` | `42fa38e9243d3f66` | Open |
| 75 | 39.0× | 6,399,942 | 164,121 | `ascii_prose` | `\b[a-z][a-z0-9_]*(?:\.[a-z][a-z0-9_]{2,})+\b` | `go_nested_repeat_ascii_anchored_001` | `7839b5dac25502c6` | Open |
| 76 | 37.8× | 226,877 | 5,997 | `literal_sparse` | `\b(?:19\|20\|21)\d{2}\b` | `dotnet_alternation_unicode_anchored_001` | `79088155b7a24482` | Open |
| 77 | 37.6× | 158,053 | 4,206 | `literal_sparse` | `\b(5\d{2}\|429)\b` | `go_alternation_unicode_anchored_002` | `31a3c218f99ba526` | Open |
| 78 | 36.1× | 2,302,210 | 63,794 | `space_run` | `[ ]+(?:AKA\|\/)[ ]+` | `dotnet_alternation_ascii_000` | `c02551fe89aa4ab9` | Open |
| 79 | 35.6× | 36,977 | 1,038 | `pattern_text` | `` refusing to allow.*without `workflow(s)?` (scope\|permission) `` | `go_alternation_unicode_001` | `8dcaffea0c5f21e0` | Open |
| 80 | 35.6× | 18,893 | 531 | `pattern_text` | `[A-Za-z0-9_.\-]+(?:/[A-Za-z0-9_.\-]+)+` | `go_nested_repeat_ascii_000` | `70658ec18e4c0717` | Open |
| 81 | 33.3× | 417,576 | 12,532 | `unicode_prose` | `(\r?\n){2,}` | `dotnet_nested_repeat_ascii_000` | `22a95993a9b4d94d` | Open |
| 82 | 33.1× | 1,441,901 | 43,524 | `alternating` | `\b(go (test\|build\|vet\|run\|mod\|get\|install\|generate\|work\|clean)\|brew (install\|upgrade\|uninstall\|reinstall\|tap)\|golangci-lint\|gofmt\|pytest\|python3? -m\|uv (run\|pip` … | `go_alternation_ascii_anchored_001` | `9d2b9d5fe029d5e2` | Open |
| 83 | 32.6× | 408,752 | 12,524 | `unicode_prose` | `(--\|#\|\\\|mysqldump\|SHOW CREATE)[^\n]*\n` | `go_alternation_unicode_000` | `e6f57c9bfa93daa8` | Open |
| 84 | 31.7× | 24,803 | 783 | `a_run_256` | `\b(espa[ñn]ol\|spanish\|castellano\|spa)\b` | `dotnet_alternation_unicode_anchored_001` | `e40bff71591b2dc0` | Open |
| 85 | 28.7× | 24,704 | 861 | `pattern_text` | `` \b(?:https?\|ftp\|ftps\|file\|jdbc\|ldap\|mailto)://[^\s<>"'{}\[\]\\^`\|]+ `` | `dotnet_alternation_unicode_anchored_001` | `6e87a5471a16f447` | Open |
| 86 | 28.5× | 234,540 | 8,232 | `literal_sparse` | `(?i)\b((MKV\|AVI\|MP4))\b` | `go_alternation_unicode_anchored_002` | `e23bf601ac7253fb` | Open |
| 87 | 28.1× | 626,008 | 22,260 | `unicode_prose` | `(?i)exit (?:code\|status) (\d+)` | `go_alternation_unicode_000` | `396561aa2ca4454f` | Open |
| 88 | 27.8× | 179,241 | 6,439 | `unicode_prose` | `Сезон\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `f7fc10b89ab93083` | Open |
| 89 | 27.8× | 179,241 | 6,439 | `unicode_prose` | `ТВ[-]*(?:(\d+))` | `dotnet_repeat_unicode_006` | `4627e38ada83eb38` | Open |
| 90 | 27.8× | 179,241 | 6,439 | `unicode_prose` | `Сезон\s*[:]*\s+(\d+)` | `dotnet_repeat_unicode_006` | `b1184da3085af016` | Open |
| 91 | 27.8× | 179,239 | 6,439 | `unicode_prose` | `Сезон\s*[:]*\s+(\d+).+(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)\s*з\s*([\w?])` | `dotnet_nested_repeat_unicode_001` | `24e4f6a0f7697b32` | Open |
| 92 | 27.8× | 179,239 | 6,439 | `unicode_prose` | `Сезон\s*[:]*\s+(\d+).+(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `489890a0b021431d` | Open |
| 93 | 27.8× | 179,239 | 6,439 | `unicode_prose` | `Сезон\s*[:]*\s+(\d+).+(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)\s*из\s*([\w?])` | `dotnet_nested_repeat_unicode_001` | `8c8d576c1ff30fe7` | Open |
| 94 | 27.8× | 179,239 | 6,439 | `unicode_prose` | `Сезон\s*[:]*\s+(\d+).+(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `e17fc4d34930efa6` | Open |
| 95 | 27.3× | 9,059 | 332 | `alternating` | `/documents/(?<documentIndex>\d*)/sentences/(?<sentenceIndex>\d*)/assessments/(?<assessmentIndex>\d*)$` | `dotnet_repeat_unicode_anchored_004` | `226f24c28167a5c0` | Open |
| 96 | 27.1× | 665,452 | 24,559 | `alternating` | `\b(espa[ñn]ol\|spanish\|castellano\|spa)\b` | `dotnet_alternation_unicode_anchored_001` | `e40bff71591b2dc0` | Open |
| 97 | 27.0× | 67,301 | 2,495 | `literal_sparse` | `(?i)\b((WS))\b` | `go_class_unicode_anchored_000` | `463513a047c69836` | Open |
| 98 | 26.6× | 583,646 | 21,972 | `ascii_prose` | `^/var/lib/(docker\|rancher\|kubelet)(/\|$)\|^/(boot\|etc)(/\|$)\|/docker(/var)?/aufs(/\|$)\|/\.timemachine` | `dotnet_alternation_ascii_anchored_001` | `b42309b043121cf0` | Open |
| 99 | 26.3× | 11,058,230 | 420,643 | `ascii_prose` | `[A-Za-z0-9_.\-]+(?:/[A-Za-z0-9_.\-]+)+` | `go_nested_repeat_ascii_000` | `70658ec18e4c0717` | Open |
| 100 | 26.2× | 1,678,530 | 64,107 | `space_run` | `(?<full>\n    (?: [A-Za-z]: )? (?: [\\/][^\\/:*?""<>\|\s]+ )+       # drive-rooted or UNC-like\n  \|     [^\\/:*?""<>\|\s]+ (?: [\\/][^\\/:*?""<>\|\s]+ )+  # relati` … | `dotnet_nested_repeat_unicode_000` | `fe2139fd01086408` | Open |
| 101 | 26.1× | 5,853,733 | 224,657 | `ascii_prose` | `[S\|s]\d+[E\|e]\d+` | `dotnet_repeat_unicode_001` | `3e47ac0b551a5ff1` | Open |
| 102 | 25.9× | 9,125,229 | 351,801 | `ascii_prose` | `[\\/,\|~_-]+\s*\|\s*[\\/,\|~_-]+` | `dotnet_alternation_unicode_001` | `5de7d8b4be4e7e8f` | Open |
| 103 | 25.9× | 109,974 | 4,254 | `pattern_text` | `(?:sk-[a-zA-Z0-9_\-\^=]{20,}\|api-key-[a-zA-Z0-9_\-]{16,}\|AIza[0-9A-Za-z\-_]{35}\|ghp_[0-9A-Za-z]{36}\|github_pat_[0-9A-Za-z_]{22,}\|glpat-[0-9A-Za-z\-_]{20,}\|hf_[0` … | `go_alternation_unicode_002` | `b948e1fabe592ff6` | Open |
| 104 | 25.7× | 995,695 | 38,767 | `ascii_prose` | `(?i)\b(?:command\|command_id\|cmd_id\|account\|account_id)\s*[=:]\s*\S+` | `go_alternation_unicode_anchored_002` | `289cec88dc3806b9` | Open |
| 105 | 25.0× | 26,788 | 1,072 | `pattern_text` | `regulatoryComplianceAssessments/(?<AssessmentName>.*?)/` | `dotnet_repeat_unicode_004` | `4ef233a16d62ed69` | Open |
| 106 | 24.9× | 546,114 | 21,972 | `ascii_prose` | `^sqlite://file:.+\?.*&?mode=memory($\|&.*)\|sqlite://(file:)?:memory:\?.*$\|^(:memory:\|memory)$` | `go_alternation_unicode_anchored_004` | `00bd71aca62f2635` | Open |
| 107 | 24.8× | 22,246 | 898 | `unicode_prose` | `^.+ · (init\|plan (\+\d+ ~\d+ -\d+\|no changes)\|planned teardown -\d+\|applied (\+\d+ ~\d+ -\d+\|no changes)\|destroyed -\d+\|promoted)$` | `go_alternation_unicode_anchored_001` | `7f89ad9fb1ba9735` | Open |
| 108 | 24.4× | 21,829 | 893 | `ascii_prose` | `^.+ · (init\|plan (\+\d+ ~\d+ -\d+\|no changes)\|planned teardown -\d+\|applied (\+\d+ ~\d+ -\d+\|no changes)\|destroyed -\d+\|promoted)$` | `go_alternation_unicode_anchored_001` | `7f89ad9fb1ba9735` | Open |
| 109 | 24.4× | 25,357 | 1,041 | `pattern_text` | `regulatoryComplianceStandards/(?<StandardName>.*?)/` | `dotnet_repeat_unicode_004` | `a2dbc57d03343deb` | Open |
| 110 | 23.8× | 22,988 | 964 | `pattern_text` | `/iotSecuritySolutions/(?<iotSolutionName>.*?)/` | `dotnet_repeat_unicode_004` | `20d816c391c48613` | Open |
| 111 | 22.8× | 16,866 | 739 | `pattern_text` | `Nullable<([\S]*)>` | `dotnet_repeat_unicode_004` | `d9201e4444fd9960` | Open |
| 112 | 22.7× | 22,500 | 993 | `pattern_text` | `regulatoryComplianceControls/(?<ControlName>.*?)/` | `dotnet_repeat_unicode_004` | `5e429ffa4ca67667` | Open |
| 113 | 22.3× | 19,835 | 888 | `pattern_text` | `/subscriptions/(?<subscriptionId>.*?)/` | `dotnet_repeat_unicode_004` | `6e70914451d4d8b7` | Open |
| 114 | 22.2× | 11,273,255 | 508,222 | `a_run_65536` | `\b[A-Za-z0-9]{32,128}\b` | `dotnet_repeat_ascii_anchored_001` | `9e3dcd0e02bbdc7f` | Open |
| 115 | 22.1× | 1,410,087 | 63,806 | `zero_run` | `\b[A-Za-z0-9]{32,128}\b` | `dotnet_repeat_ascii_anchored_001` | `9e3dcd0e02bbdc7f` | Open |
| 116 | 22.1× | 1,409,743 | 63,826 | `literal_dense` | `\b[A-Za-z0-9]{32,128}\b` | `dotnet_repeat_ascii_anchored_001` | `9e3dcd0e02bbdc7f` | Open |
| 117 | 22.1× | 1,410,603 | 63,889 | `literal_sparse` | `\b[A-Za-z0-9]{32,128}\b` | `dotnet_repeat_ascii_anchored_001` | `9e3dcd0e02bbdc7f` | Open |
| 118 | 22.0× | 458,793 | 20,839 | `a_run_65536` | `Сезон\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `f7fc10b89ab93083` | Open |
| 119 | 22.0× | 458,793 | 20,839 | `a_run_65536` | `ТВ[-]*(?:(\d+))` | `dotnet_repeat_unicode_006` | `4627e38ada83eb38` | Open |
| 120 | 22.0× | 458,793 | 20,839 | `a_run_65536` | `Сезон\s*[:]*\s+(\d+)` | `dotnet_repeat_unicode_006` | `b1184da3085af016` | Open |
| 121 | 22.0× | 458,791 | 20,839 | `a_run_65536` | `Сезон\s*[:]*\s+(\d+).+(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)\s*з\s*([\w?])` | `dotnet_nested_repeat_unicode_001` | `24e4f6a0f7697b32` | Open |
| 122 | 22.0× | 458,791 | 20,839 | `a_run_65536` | `Сезон\s*[:]*\s+(\d+).+(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `489890a0b021431d` | Open |
| 123 | 22.0× | 458,791 | 20,839 | `a_run_65536` | `Сезон\s*[:]*\s+(\d+).+(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)\s*из\s*([\w?])` | `dotnet_nested_repeat_unicode_001` | `8c8d576c1ff30fe7` | Open |
| 124 | 22.0× | 458,791 | 20,839 | `a_run_65536` | `Сезон\s*[:]*\s+(\d+).+(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `e17fc4d34930efa6` | Open |
| 125 | 22.0× | 705,575 | 32,062 | `a_run_4096` | `\b[A-Za-z0-9]{32,128}\b` | `dotnet_repeat_ascii_anchored_001` | `9e3dcd0e02bbdc7f` | Open |
| 126 | 22.0× | 204,928 | 9,328 | `alternating` | `bytes ([0-9]+)-([0-9]+)/([0-9]+\|\\*)` | `go_alternation_ascii_000` | `db50b366dfd87bee` | Open |
| 127 | 21.8× | 18,416 | 843 | `pattern_text` | `assessments/(?<AssessmentName>.*?)/` | `dotnet_repeat_unicode_004` | `b7f07af4684a9f82` | Open |
| 128 | 21.7× | 91,239 | 4,210 | `literal_sparse` | `\b(?:Partita\s*IVA\|P\.?\s?IVA\|C\.?F\.?)\s*[:#]?\s*\d{11}\b` | `go_alternation_unicode_anchored_003` | `dd6671dfffcac58d` | Open |
| 129 | 21.7× | 30,491 | 1,407 | `pattern_text` | `\[FINAL.+\](?<final_answer>.+)` | `dotnet_repeat_unicode_004` | `a26ec588445f08f8` | Open |
| 130 | 21.5× | 200,745 | 9,319 | `alternating` | `Сезон\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `f7fc10b89ab93083` | Open |
| 131 | 21.5× | 200,745 | 9,319 | `alternating` | `ТВ[-]*(?:(\d+))` | `dotnet_repeat_unicode_006` | `4627e38ada83eb38` | Open |
| 132 | 21.5× | 200,745 | 9,319 | `alternating` | `Сезон\s*[:]*\s+(\d+)` | `dotnet_repeat_unicode_006` | `b1184da3085af016` | Open |
| 133 | 21.5× | 200,743 | 9,319 | `alternating` | `Сезон\s*[:]*\s+(\d+).+(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)\s*з\s*([\w?])` | `dotnet_nested_repeat_unicode_001` | `24e4f6a0f7697b32` | Open |
| 134 | 21.5× | 200,743 | 9,319 | `alternating` | `Сезон\s*[:]*\s+(\d+).+(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `489890a0b021431d` | Open |
| 135 | 21.5× | 200,743 | 9,319 | `alternating` | `Сезон\s*[:]*\s+(\d+).+(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)\s*из\s*([\w?])` | `dotnet_nested_repeat_unicode_001` | `8c8d576c1ff30fe7` | Open |
| 136 | 21.5× | 200,743 | 9,319 | `alternating` | `Сезон\s*[:]*\s+(\d+).+(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `e17fc4d34930efa6` | Open |
| 137 | 21.5× | 206,406 | 9,597 | `literal_dense` | `(Dual\|[Nn]acional\|[Dd]ublado)` | `dotnet_alternation_ascii_000` | `0f886f2f54607566` | Open |
| 138 | 21.1× | 134,441 | 6,359 | `ascii_prose` | `Сезон\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `f7fc10b89ab93083` | Open |
| 139 | 21.1× | 134,441 | 6,359 | `ascii_prose` | `ТВ[-]*(?:(\d+))` | `dotnet_repeat_unicode_006` | `4627e38ada83eb38` | Open |
| 140 | 21.1× | 134,441 | 6,359 | `ascii_prose` | `Сезон\s*[:]*\s+(\d+)` | `dotnet_repeat_unicode_006` | `b1184da3085af016` | Open |
| 141 | 21.1× | 134,439 | 6,359 | `ascii_prose` | `Сезон\s*[:]*\s+(\d+).+(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)\s*з\s*([\w?])` | `dotnet_nested_repeat_unicode_001` | `24e4f6a0f7697b32` | Open |
| 142 | 21.1× | 134,439 | 6,359 | `ascii_prose` | `Сезон\s*[:]*\s+(\d+).+(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `489890a0b021431d` | Open |
| 143 | 21.1× | 134,439 | 6,359 | `ascii_prose` | `Сезон\s*[:]*\s+(\d+).+(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)\s*из\s*([\w?])` | `dotnet_nested_repeat_unicode_001` | `8c8d576c1ff30fe7` | Open |
| 144 | 21.1× | 134,439 | 6,359 | `ascii_prose` | `Сезон\s*[:]*\s+(\d+).+(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `e17fc4d34930efa6` | Open |
| 145 | 20.8× | 14,961 | 721 | `pattern_text` | `(?i)(?:^\|\s)(?:/users/\|/home/\|/private/\|/tmp/\|~/)\S+` | `go_alternation_unicode_anchored_003` | `9d543809b988c03b` | Open |
| 146 | 20.6× | 6,756 | 328 | `a_run_65536` | `^\s*async\s+\([^)]*\)\s*=>` | `dotnet_repeat_unicode_anchored_001` | `4f4d8f9d7f0053ae` | Open |
| 147 | 20.5× | 6,773 | 330 | `a_run_65536` | `(?i)^\s*["']?(name\|displayName\|version\|author)["']?\s*:\s*(.*?)\s*,?\s*$` | `go_alternation_unicode_anchored_001` | `0af0bf33b7f38008` | Open |
| 148 | 20.5× | 15,435 | 754 | `pattern_text` | `/iotHubs/(?<iotHubName>.*?)/` | `dotnet_repeat_unicode_004` | `9338853ee3fb7ee1` | Open |
| 149 | 20.5× | 6,751 | 330 | `a_run_65536` | `^\<a +(?:name\|id)=\"([\w \-\.]+)\" *\>$` | `dotnet_alternation_unicode_anchored_000` | `0f877d9b66791c74` | Open |
| 150 | 20.3× | 6,744 | 332 | `a_run_65536` | `\[(\d{4})\]$` | `dotnet_repeat_unicode_anchored_004` | `ffa60dc928fe0812` | Open |
| 151 | 20.3× | 6,744 | 332 | `a_run_65536` | `\(\d{4}\)$` | `dotnet_repeat_unicode_anchored_005` | `573b5cba01912312` | Open |
| 152 | 20.2× | 369,168 | 18,283 | `alternating` | `(?m)(\/\*[\s\S]*?\*\/)\|(--.+$)` | `go_alternation_unicode_anchored_004` | `f380860e5997a522` | Open |
| 153 | 19.9× | 6,763 | 340 | `a_run_65536` | `\bE(\d{2,4}[A-Za-z]?)$` | `dotnet_repeat_unicode_anchored_004` | `b6817650a25f53ba` | Open |
| 154 | 19.9× | 6,763 | 340 | `a_run_65536` | `\bS(\d{2,4})E(\d{2,4}[A-Za-z]?)$` | `dotnet_repeat_unicode_anchored_004` | `488bda679e60531e` | Open |
| 155 | 19.8× | 435,864 | 21,972 | `ascii_prose` | `(?i)\btoday(?:[\s,]+(?:at){0,1}\s*\|[\s,]*\|$)` | `dotnet_alternation_unicode_anchored_001` | `3dd347f61fb57bf7` | Open |
| 156 | 19.7× | 57,420 | 2,919 | `literal_sparse` | `Сезон\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `f7fc10b89ab93083` | Open |
| 157 | 19.7× | 57,420 | 2,919 | `literal_sparse` | `Сезон\s*[:]*\s+(\d+)` | `dotnet_repeat_unicode_006` | `b1184da3085af016` | Open |
| 158 | 19.7× | 57,418 | 2,919 | `literal_sparse` | `Сезон\s*[:]*\s+(\d+).+(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)\s*з\s*([\w?])` | `dotnet_nested_repeat_unicode_001` | `24e4f6a0f7697b32` | Open |
| 159 | 19.7× | 57,418 | 2,919 | `literal_sparse` | `Сезон\s*[:]*\s+(\d+).+(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `489890a0b021431d` | Open |
| 160 | 19.7× | 57,418 | 2,919 | `literal_sparse` | `Сезон\s*[:]*\s+(\d+).+(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)\s*из\s*([\w?])` | `dotnet_nested_repeat_unicode_001` | `8c8d576c1ff30fe7` | Open |
| 161 | 19.7× | 57,418 | 2,919 | `literal_sparse` | `Сезон\s*[:]*\s+(\d+).+(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `e17fc4d34930efa6` | Open |
| 162 | 19.7× | 57,385 | 2,919 | `newline_run` | `Сезон\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `f7fc10b89ab93083` | Open |
| 163 | 19.7× | 57,385 | 2,919 | `space_run` | `Сезон\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `f7fc10b89ab93083` | Open |
| 164 | 19.7× | 57,385 | 2,919 | `zero_run` | `Сезон\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `f7fc10b89ab93083` | Open |
| 165 | 19.7× | 57,385 | 2,919 | `newline_run` | `ТВ[-]*(?:(\d+))` | `dotnet_repeat_unicode_006` | `4627e38ada83eb38` | Open |
| 166 | 19.7× | 57,385 | 2,919 | `space_run` | `ТВ[-]*(?:(\d+))` | `dotnet_repeat_unicode_006` | `4627e38ada83eb38` | Open |
| 167 | 19.7× | 57,385 | 2,919 | `zero_run` | `ТВ[-]*(?:(\d+))` | `dotnet_repeat_unicode_006` | `4627e38ada83eb38` | Open |
| 168 | 19.7× | 57,385 | 2,919 | `newline_run` | `Сезон\s*[:]*\s+(\d+)` | `dotnet_repeat_unicode_006` | `b1184da3085af016` | Open |
| 169 | 19.7× | 57,385 | 2,919 | `space_run` | `Сезон\s*[:]*\s+(\d+)` | `dotnet_repeat_unicode_006` | `b1184da3085af016` | Open |
| 170 | 19.7× | 57,385 | 2,919 | `zero_run` | `Сезон\s*[:]*\s+(\d+)` | `dotnet_repeat_unicode_006` | `b1184da3085af016` | Open |
| 171 | 19.7× | 57,383 | 2,919 | `newline_run` | `Сезон\s*[:]*\s+(\d+).+(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)\s*з\s*([\w?])` | `dotnet_nested_repeat_unicode_001` | `24e4f6a0f7697b32` | Open |
| 172 | 19.7× | 57,383 | 2,919 | `space_run` | `Сезон\s*[:]*\s+(\d+).+(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)\s*з\s*([\w?])` | `dotnet_nested_repeat_unicode_001` | `24e4f6a0f7697b32` | Open |
| 173 | 19.7× | 57,383 | 2,919 | `zero_run` | `Сезон\s*[:]*\s+(\d+).+(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)\s*з\s*([\w?])` | `dotnet_nested_repeat_unicode_001` | `24e4f6a0f7697b32` | Open |
| 174 | 19.7× | 57,383 | 2,919 | `newline_run` | `Сезон\s*[:]*\s+(\d+).+(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `489890a0b021431d` | Open |
| 175 | 19.7× | 57,383 | 2,919 | `space_run` | `Сезон\s*[:]*\s+(\d+).+(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `489890a0b021431d` | Open |
| 176 | 19.7× | 57,383 | 2,919 | `zero_run` | `Сезон\s*[:]*\s+(\d+).+(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `489890a0b021431d` | Open |
| 177 | 19.7× | 57,383 | 2,919 | `newline_run` | `Сезон\s*[:]*\s+(\d+).+(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)\s*из\s*([\w?])` | `dotnet_nested_repeat_unicode_001` | `8c8d576c1ff30fe7` | Open |
| 178 | 19.7× | 57,383 | 2,919 | `space_run` | `Сезон\s*[:]*\s+(\d+).+(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)\s*из\s*([\w?])` | `dotnet_nested_repeat_unicode_001` | `8c8d576c1ff30fe7` | Open |
| 179 | 19.7× | 57,383 | 2,919 | `zero_run` | `Сезон\s*[:]*\s+(\d+).+(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)\s*из\s*([\w?])` | `dotnet_nested_repeat_unicode_001` | `8c8d576c1ff30fe7` | Open |
| 180 | 19.7× | 57,383 | 2,919 | `newline_run` | `Сезон\s*[:]*\s+(\d+).+(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `e17fc4d34930efa6` | Open |
| 181 | 19.7× | 57,383 | 2,919 | `space_run` | `Сезон\s*[:]*\s+(\d+).+(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `e17fc4d34930efa6` | Open |
| 182 | 19.7× | 57,383 | 2,919 | `zero_run` | `Сезон\s*[:]*\s+(\d+).+(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `e17fc4d34930efa6` | Open |
| 183 | 19.7× | 57,371 | 2,919 | `literal_dense` | `Сезон\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `f7fc10b89ab93083` | Open |
| 184 | 19.7× | 57,371 | 2,919 | `literal_dense` | `ТВ[-]*(?:(\d+))` | `dotnet_repeat_unicode_006` | `4627e38ada83eb38` | Open |
| 185 | 19.7× | 57,371 | 2,919 | `literal_dense` | `Сезон\s*[:]*\s+(\d+)` | `dotnet_repeat_unicode_006` | `b1184da3085af016` | Open |
| 186 | 19.7× | 57,369 | 2,919 | `literal_dense` | `Сезон\s*[:]*\s+(\d+).+(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)\s*з\s*([\w?])` | `dotnet_nested_repeat_unicode_001` | `24e4f6a0f7697b32` | Open |
| 187 | 19.7× | 57,369 | 2,919 | `literal_dense` | `Сезон\s*[:]*\s+(\d+).+(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `489890a0b021431d` | Open |
| 188 | 19.7× | 57,369 | 2,919 | `literal_dense` | `Сезон\s*[:]*\s+(\d+).+(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)\s*из\s*([\w?])` | `dotnet_nested_repeat_unicode_001` | `8c8d576c1ff30fe7` | Open |
| 189 | 19.7× | 57,369 | 2,919 | `literal_dense` | `Сезон\s*[:]*\s+(\d+).+(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `e17fc4d34930efa6` | Open |
| 190 | 19.6× | 45,153 | 2,302 | `a_run_256` | `\b[A-Za-z0-9]{32,128}\b` | `dotnet_repeat_ascii_anchored_001` | `9e3dcd0e02bbdc7f` | Open |
| 191 | 19.6× | 57,420 | 2,929 | `literal_sparse` | `ТВ[-]*(?:(\d+))` | `dotnet_repeat_unicode_006` | `4627e38ada83eb38` | Open |
| 192 | 19.5× | 427,387 | 21,972 | `ascii_prose` | `(?i)\btomorrow(?:[\s,]+(?:at){0,1}\s*\|[\s,]*\|$)` | `dotnet_alternation_unicode_anchored_001` | `d2b41366e5d5cd5d` | Open |
| 193 | 19.4× | 123,483 | 6,368 | `ascii_prose` | `bytes ([0-9]+)-([0-9]+)/([0-9]+\|\\*)` | `go_alternation_ascii_000` | `db50b366dfd87bee` | Open |
| 194 | 18.8× | 16,725 | 889 | `unicode_prose` | `^.*\.(yaml\|yml\|json\|jsonnet)$` | `go_alternation_unicode_anchored_001` | `158a8cb6d579fc1a` | Open |
| 195 | 18.7× | 16,470 | 883 | `ascii_prose` | `^.*\.(yaml\|yml\|json\|jsonnet)$` | `go_alternation_unicode_anchored_001` | `158a8cb6d579fc1a` | Open |
| 196 | 18.6× | 6,179 | 332 | `unicode_prose` | `/documents/(?<documentIndex>\d*)/sentences/(?<sentenceIndex>\d*)/assessments/(?<assessmentIndex>\d*)$` | `dotnet_repeat_unicode_anchored_004` | `226f24c28167a5c0` | Open |
| 197 | 18.6× | 6,736 | 362 | `a_run_65536` | `-$` | `go_assertion_ascii_anchored_001` | `07d01e07b497f174` | Open |
| 198 | 18.4× | 6,099 | 332 | `ascii_prose` | `/documents/(?<documentIndex>\d*)/sentences/(?<sentenceIndex>\d*)/assessments/(?<assessmentIndex>\d*)$` | `dotnet_repeat_unicode_anchored_004` | `226f24c28167a5c0` | Open |
| 199 | 18.2× | 6,183 | 340 | `ascii_prose` | `^\w+-az\w+$` | `dotnet_repeat_unicode_anchored_001` | `9d8abdd451e878d5` | Open |
| 200 | 18.2× | 6,180 | 340 | `ascii_prose` | `^\w+-azurerm\w+$` | `dotnet_repeat_unicode_anchored_001` | `8065024e55be3e88` | Open |
| 201 | 18.1× | 9,822 | 543 | `pattern_text` | `\b[a-z][a-z0-9_]*(?:\.[a-z][a-z0-9_]{2,})+\b` | `go_nested_repeat_ascii_anchored_001` | `7839b5dac25502c6` | Open |
| 202 | 17.8× | 295,294 | 16,576 | `ascii_prose` | ` ^if \| if  ` | `go_alternation_ascii_anchored_001` | `ef2d7e7e46dce06f` | Open |
| 203 | 17.8× | 436,936 | 24,559 | `alternating` | `\b(?:Legendado\|Leg\|Dublado\|Dub\|[AÁ]udio)\b` | `dotnet_alternation_unicode_anchored_001` | `e5d41db3cafdd14a` | Open |
| 204 | 17.7× | 10,416 | 588 | `pattern_text` | `(?i)(?:git\+)?(?:https?\|ftps?\|ssh\|git\|s3\|gs)://` | `go_alternation_unicode_001` | `c63e2e956dd54b60` | Open |
| 205 | 17.6× | 14,818 | 842 | `pattern_text` | `/locations/(?<Location>.*?)/` | `dotnet_repeat_unicode_004` | `fd8f184b6346780e` | Open |
| 206 | 17.5× | 28,713 | 1,639 | `a_run_4096` | `Сезон\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `f7fc10b89ab93083` | Open |
| 207 | 17.5× | 28,713 | 1,639 | `a_run_4096` | `ТВ[-]*(?:(\d+))` | `dotnet_repeat_unicode_006` | `4627e38ada83eb38` | Open |
| 208 | 17.5× | 28,713 | 1,639 | `a_run_4096` | `Сезон\s*[:]*\s+(\d+)` | `dotnet_repeat_unicode_006` | `b1184da3085af016` | Open |
| 209 | 17.5× | 28,711 | 1,639 | `a_run_4096` | `Сезон\s*[:]*\s+(\d+).+(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)\s*з\s*([\w?])` | `dotnet_nested_repeat_unicode_001` | `24e4f6a0f7697b32` | Open |
| 210 | 17.5× | 28,711 | 1,639 | `a_run_4096` | `Сезон\s*[:]*\s+(\d+).+(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `489890a0b021431d` | Open |
| 211 | 17.5× | 28,711 | 1,639 | `a_run_4096` | `Сезон\s*[:]*\s+(\d+).+(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)\s*из\s*([\w?])` | `dotnet_nested_repeat_unicode_001` | `8c8d576c1ff30fe7` | Open |
| 212 | 17.5× | 28,711 | 1,639 | `a_run_4096` | `Сезон\s*[:]*\s+(\d+).+(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `e17fc4d34930efa6` | Open |
| 213 | 17.5× | 515,748 | 29,548 | `unicode_prose` | `(?i)(sk-[a-zA-Z0-9]{8,}\|sk_live_[a-zA-Z0-9]+\|Bearer\s+[a-zA-Z0-9._\-]+\|(?:key\|token)=[a-zA-Z0-9._\-]+)` | `go_alternation_unicode_000` | `bae33f2877b4e2f1` | Open |
| 214 | 17.2× | 110,743 | 6,448 | `unicode_prose` | `bytes ([0-9]+)-([0-9]+)/([0-9]+\|\\*)` | `go_alternation_ascii_000` | `db50b366dfd87bee` | Open |
| 215 | 17.1× | 163,981 | 9,576 | `zero_run` | `(0[xX][\da-fA-F]+\|0[bB][0-9]+\|0[oO][0-9]+)` | `dotnet_alternation_unicode_000` | `66f1b6ccd7b96547` | Open |
| 216 | 17.1× | 185,500 | 10,838 | `literal_sparse` | `(?:\\\|\/\|^)(?:extras\|extrafanart\|behind the scenes\|deleted scenes\|featurettes\|interviews\|other\|scenes\|sample[s]?\|shorts\|trailers)(?:\\\|\/)` | `dotnet_alternation_ascii_anchored_000` | `a129b6110aea1cce` | Open |
| 217 | 16.8× | 2,504,539 | 149,106 | `ascii_prose` | `(?i)(?:^\|[\n.;])\s*deprecated\b` | `go_alternation_unicode_anchored_003` | `6e82a9261394cce9` | Open |
| 218 | 16.5× | 363,281 | 21,972 | `ascii_prose` | `\b(part\|special\|edition\|christmas)\b\s?` | `dotnet_alternation_unicode_anchored_001` | `521af9eb8b408b10` | Open |
| 219 | 16.4× | 121,105 | 7,365 | `literal_dense` | `-(ci\|dev)` | `dotnet_alternation_ascii_000` | `8022e08fc48b1a16` | Open |
| 220 | 16.2× | 165,941 | 10,256 | `literal_sparse` | `\b(?<rawhd>TrollHD\|RawHD\|1080i[-_. ]HDTV\|Raw[-_. ]HD\|MPEG[-_. ]?2)\b` | `dotnet_alternation_ascii_anchored_000` | `d30f24e8e7e9f440` | Open |
| 221 | 16.1× | 11,883 | 739 | `pattern_text` | `Global(.*)EndGlobal` | `dotnet_repeat_unicode_004` | `1c31a1ab1c103499` | Open |
| 222 | 16.0× | 393,601 | 24,568 | `alternating` | ` ^if \| if  ` | `go_alternation_ascii_anchored_001` | `ef2d7e7e46dce06f` | Open |
| 223 | 15.9× | 2,193 | 138 | `empty` | `#define V8_BUILD_NUMBER (\d+)` | `dotnet_repeat_unicode_003` | `ed4827d0f9e2d0da` | Open |
| 224 | 15.8× | 514,263 | 32,528 | `alternating` | `active\|pending` | `go_alternation_ascii_000` | `41d122553d4167e0` | Open |
| 225 | 15.7× | 520,818 | 33,163 | `alternating` | `(0[xX][\da-fA-F]+\|0[bB][0-9]+\|0[oO][0-9]+)` | `dotnet_alternation_unicode_000` | `66f1b6ccd7b96547` | Open |
| 226 | 15.6× | 12,803 | 819 | `pattern_text` | `/resourceGroups/(?<RG>.*?)/` | `dotnet_repeat_unicode_004` | `a0a1e6643e6f07be` | Open |
| 227 | 15.4× | 258,922 | 16,783 | `unicode_prose` | `(?i)\bIČO?\s*[:#]?\s*(?:\d{3}\s?\d{2}\s?\d{3}\|\d{8})\b` | `go_alternation_unicode_anchored_002` | `1eedcfaa42fa85c5` | Open |
| 228 | 15.3× | 155,711 | 10,184 | `literal_sparse` | `(?i)\bSIRET\s*[:#]?\s*\d{3}\s?\d{3}\s?\d{3}\s?(?:\d{5}\|\d{3}\s?\d{2})\b` | `go_alternation_unicode_anchored_002` | `3873ff3557462216` | Open |
| 229 | 15.3× | 10,279 | 674 | `pattern_text` | `KitsRoot\d*` | `dotnet_repeat_unicode_005` | `62122866adfa1232` | Open |
| 230 | 15.2× | 235,009 | 15,507 | `literal_sparse` | `(?i)\b(monday\|tuesday\|wednesday\|thursday\|friday\|saturday\|sunday)\s+at\s+` | `dotnet_alternation_unicode_anchored_001` | `e8448155634a5931` | Open |
| 231 | 15.1× | 6,211 | 412 | `ascii_prose` | `github(?:\.com)?[:/]+([^/]+)/([^/#]+?)(?:\.git)?$` | `dotnet_repeat_unicode_anchored_005` | `17ff21f379ccdef8` | Open |
| 232 | 15.0× | 249,012 | 16,567 | `ascii_prose` | `\b(espa[ñn]ol\|spanish\|castellano\|spa)\b` | `dotnet_alternation_unicode_anchored_001` | `e40bff71591b2dc0` | Open |
| 233 | 14.8× | 581,916 | 39,279 | `unicode_prose` | `(?i)hugo\|staticcheck\.conf\|^testenv\.go$` | `go_alternation_unicode_anchored_004` | `54dd93a281ba9ad2` | Open |
| 234 | 14.7× | 246,287 | 16,792 | `unicode_prose` | ` ^if \| if  ` | `go_alternation_ascii_anchored_001` | `ef2d7e7e46dce06f` | Open |
| 235 | 14.5× | 40,897,625 | 2,818,360 | `a_run_65536` | `[\"'].+?[\"']\|[^ ]+` | `dotnet_alternation_unicode_001` | `dc20cccc976d0500` | Open |
| 236 | 14.5× | 5,118,089 | 352,783 | `literal_sparse` | `[\"'].+?[\"']\|[^ ]+` | `dotnet_alternation_unicode_001` | `dc20cccc976d0500` | Open |
| 237 | 14.5× | 5,114,969 | 352,568 | `zero_run` | `[\"'].+?[\"']\|[^ ]+` | `dotnet_alternation_unicode_001` | `dc20cccc976d0500` | Open |
| 238 | 14.5× | 5,113,721 | 352,482 | `literal_dense` | `[\"'].+?[\"']\|[^ ]+` | `dotnet_alternation_unicode_001` | `dc20cccc976d0500` | Open |
| 239 | 14.5× | 2,559,065 | 176,440 | `a_run_4096` | `[\"'].+?[\"']\|[^ ]+` | `dotnet_alternation_unicode_001` | `dc20cccc976d0500` | Open |
| 240 | 14.5× | 5,098,585 | 352,568 | `newline_run` | `[\"'].+?[\"']\|[^ ]+` | `dotnet_alternation_unicode_001` | `dc20cccc976d0500` | Open |
| 241 | 14.4× | 162,905 | 11,320 | `a_run_256` | `[\"'].+?[\"']\|[^ ]+` | `dotnet_alternation_unicode_001` | `dc20cccc976d0500` | Open |
| 242 | 14.4× | 10,618 | 739 | `pattern_text` | `Bitrate: (.+)File` | `dotnet_repeat_unicode_003` | `bcfc8579e19e9028` | Open |
| 243 | 14.3× | 467,567 | 32,628 | `alternating` | `\b(?:(?<q480p>480p\|640x480\|848x480)\|(?<q576p>576p)\|(?<q720p>720p\|1280x720)\|(?<q1080p>1080p\|1920x1080))\b` | `dotnet_alternation_ascii_anchored_000` | `98c1e5fcf9d4c030` | Open |
| 244 | 14.0× | 2,298,571 | 164,160 | `unicode_prose` | `\b[a-z][a-z0-9_]*(?:\.[a-z][a-z0-9_]{2,})+\b` | `go_nested_repeat_ascii_anchored_001` | `7839b5dac25502c6` | Open |
| 245 | 13.8× | 96,470 | 7,010 | `a_run_65536` | `\b(?:CUI\|CIF)\s*[:#]?\s*(?:RO)?\d{2,10}\b` | `go_alternation_unicode_anchored_003` | `d8f19cbbd7f51497` | Open |
| 246 | 13.7× | 133,242 | 9,725 | `literal_dense` | `[/+]json($\|;)` | `go_alternation_ascii_anchored_001` | `6c39f183c31fc573` | Open |
| 247 | 13.6× | 133,242 | 9,769 | `literal_dense` | `[/+]json(;\|$)` | `go_alternation_ascii_anchored_001` | `06ccbe830215d39b` | Open |
| 248 | 13.6× | 3,029,258 | 222,526 | `alternating` | `(?i)(password\|passwd\|pwd\|secret\|token\|api[_-]?key\|db[_-]?cred)` | `go_alternation_unicode_000` | `9ffd7124a5450da5` | Open |
| 249 | 13.6× | 11,257,944 | 829,784 | `alternating` | `_(?:[^_\\\n]\|\\.)*_` | `go_alternation_unicode_001` | `70b86ea6efa29e8a` | Open |
| 250 | 13.5× | 9,246 | 683 | `pattern_text` | `Format: (.+) \/` | `dotnet_repeat_unicode_003` | `152c83ec51328037` | Open |
| 251 | 13.3× | 7,465 | 562 | `pattern_text` | `(?i)(?:^\|[\n.;])\s*deprecated\b` | `go_alternation_unicode_anchored_003` | `6e82a9261394cce9` | Open |
| 252 | 13.3× | 983,073 | 74,100 | `a_run_65536` | `(?i)\bSIRET\s*[:#]?\s*\d{3}\s?\d{3}\s?\d{3}\s?(?:\d{5}\|\d{3}\s?\d{2})\b` | `go_alternation_unicode_anchored_002` | `3873ff3557462216` | Open |
| 253 | 13.2× | 430,113 | 32,628 | `alternating` | `(?i)\bSIRET\s*[:#]?\s*\d{3}\s?\d{3}\s?\d{3}\s?(?:\d{5}\|\d{3}\s?\d{2})\b` | `go_alternation_unicode_anchored_002` | `3873ff3557462216` | Open |
| 254 | 13.1× | 42,902 | 3,266 | `alternating` | `\b(?:CUI\|CIF)\s*[:#]?\s*(?:RO)?\d{2,10}\b` | `go_alternation_unicode_anchored_003` | `d8f19cbbd7f51497` | Open |
| 255 | 13.1× | 16,139 | 1,235 | `pattern_text` | `\[(?:.*?)\]\|\((?:.*?)\)` | `dotnet_alternation_unicode_001` | `449a021586d1a194` | Open |
| 256 | 13.1× | 290,720 | 22,260 | `unicode_prose` | `(?i)\byesterday(?:[\s,]+(?:at){0,1}\s*\|[\s,]*\|$)` | `dotnet_alternation_unicode_anchored_001` | `43cf82c3d90a1968` | Open |
| 257 | 13.1× | 290,593 | 22,260 | `unicode_prose` | `(?i)\bSIRET\s*[:#]?\s*\d{3}\s?\d{3}\s?\d{3}\s?(?:\d{5}\|\d{3}\s?\d{2})\b` | `go_alternation_unicode_anchored_002` | `3873ff3557462216` | Open |
| 258 | 13.0× | 828,170 | 63,786 | `literal_dense` | `(?i)(?:^\|[\n.;])\s*deprecated\b` | `go_alternation_unicode_anchored_003` | `6e82a9261394cce9` | Open |
| 259 | 12.9× | 7,780 | 603 | `pattern_text` | `\b(?:authed\|pub\|r)\.(?:Get\|Post\|Delete)\("([^"]+)"` | `go_alternation_unicode_anchored_003` | `9120e28891e01468` | Open |
| 260 | 12.9× | 286,235 | 22,260 | `unicode_prose` | `(?i)\btoday(?:[\s,]+(?:at){0,1}\s*\|[\s,]*\|$)` | `dotnet_alternation_unicode_anchored_001` | `3dd347f61fb57bf7` | Open |
| 261 | 12.8× | 6,667,927 | 519,407 | `literal_dense` | `KitsRoot\d*` | `dotnet_repeat_unicode_005` | `62122866adfa1232` | Open |
| 262 | 12.8× | 122,913 | 9,588 | `newline_run` | `(?i)\bSIRET\s*[:#]?\s*\d{3}\s?\d{3}\s?\d{3}\s?(?:\d{5}\|\d{3}\s?\d{2})\b` | `go_alternation_unicode_anchored_002` | `3873ff3557462216` | Open |
| 263 | 12.8× | 122,913 | 9,588 | `space_run` | `(?i)\bSIRET\s*[:#]?\s*\d{3}\s?\d{3}\s?\d{3}\s?(?:\d{5}\|\d{3}\s?\d{2})\b` | `go_alternation_unicode_anchored_002` | `3873ff3557462216` | Open |
| 264 | 12.8× | 122,913 | 9,588 | `zero_run` | `(?i)\bSIRET\s*[:#]?\s*\d{3}\s?\d{3}\s?\d{3}\s?(?:\d{5}\|\d{3}\s?\d{2})\b` | `go_alternation_unicode_anchored_002` | `3873ff3557462216` | Open |
| 265 | 12.8× | 211,276 | 16,567 | `ascii_prose` | `(?i)\bIČO?\s*[:#]?\s*(?:\d{3}\s?\d{2}\s?\d{3}\|\d{8})\b` | `go_alternation_unicode_anchored_002` | `1eedcfaa42fa85c5` | Open |
| 266 | 12.7× | 29,138 | 2,298 | `ascii_prose` | `\b(?:CUI\|CIF)\s*[:#]?\s*(?:RO)?\d{2,10}\b` | `go_alternation_unicode_anchored_003` | `d8f19cbbd7f51497` | Open |
| 267 | 12.7× | 29,510 | 2,330 | `unicode_prose` | `\b(?:CUI\|CIF)\s*[:#]?\s*(?:RO)?\d{2,10}\b` | `go_alternation_unicode_anchored_003` | `d8f19cbbd7f51497` | Open |
| 268 | 12.7× | 7,491 | 592 | `pattern_text` | ` \b((?:file\|dir):\S+) in  ` | `go_alternation_unicode_anchored_002` | `e6e089b97d9192b8` | Open |
| 269 | 12.6× | 26,694 | 2,114 | `pattern_text` | `[\\/,\|~_-]+\s*\|\s*[\\/,\|~_-]+` | `dotnet_alternation_unicode_001` | `5de7d8b4be4e7e8f` | Open |
| 270 | 12.5× | 91,185 | 7,278 | `literal_sparse` | `(?i)\bIČO?\s*[:#]?\s*(?:\d{3}\s?\d{2}\s?\d{3}\|\d{8})\b` | `go_alternation_unicode_anchored_002` | `1eedcfaa42fa85c5` | Open |
| 271 | 12.5× | 464,841 | 37,185 | `unicode_prose` | `d+(.d+)+` | `dotnet_nested_repeat_unicode_000` | `20c182a31b919d3f` | Open |
| 272 | 12.4× | 90,188 | 7,279 | `literal_dense` | `(?i)\bIČO?\s*[:#]?\s*(?:\d{3}\s?\d{2}\s?\d{3}\|\d{8})\b` | `go_alternation_unicode_anchored_002` | `1eedcfaa42fa85c5` | Open |
| 273 | 12.4× | 2,748,854 | 222,514 | `alternating` | `\b([a-f0-9]+)\b` | `dotnet_repeat_ascii_anchored_001` | `1772fb249470fa29` | Open |
| 274 | 12.3× | 61,473 | 4,980 | `a_run_4096` | `(?i)\bSIRET\s*[:#]?\s*\d{3}\s?\d{3}\s?\d{3}\s?(?:\d{5}\|\d{3}\s?\d{2})\b` | `go_alternation_unicode_anchored_002` | `3873ff3557462216` | Open |
| 275 | 12.3× | 787,175 | 64,017 | `literal_dense` | `tt(\d+)` | `dotnet_repeat_unicode_003` | `ba40a0675615148f` | Open |
| 276 | 12.3× | 7,882 | 642 | `pattern_text` | `href="(.+?)"` | `dotnet_repeat_unicode_002` | `c389cf009b4c689c` | Open |
| 277 | 12.2× | 6,225,967 | 508,872 | `a_run_65536` | `(^\|[^0-9A-Za-z_])` | `go_alternation_unicode_anchored_000` | `1ecf34f6b53f68f1` | Open |
| 278 | 12.2× | 9,997 | 819 | `pattern_text` | `var link_out = "(.*)"` | `dotnet_repeat_unicode_004` | `e0011d54ae2e5e0f` | Open |
| 279 | 12.2× | 9,566 | 786 | `pattern_text` | `Authorization:\s*Bearer\s+\S+` | `dotnet_repeat_unicode_005` | `60c72023e7ec784c` | Open |
| 280 | 12.1× | 778,477 | 64,455 | `literal_sparse` | `(^\|[^0-9A-Za-z_])` | `go_alternation_unicode_anchored_000` | `1ecf34f6b53f68f1` | Open |
| 281 | 12.1× | 778,287 | 64,456 | `literal_dense` | `(^\|[^0-9A-Za-z_])` | `go_alternation_unicode_anchored_000` | `1ecf34f6b53f68f1` | Open |
| 282 | 12.0× | 7,047 | 586 | `pattern_text` | `(?:^\|\s)(?:<[^>]+>\|\[[^\]]+\])` | `go_alternation_unicode_anchored_003` | `d7721c236aa7fa9d` | Open |
| 283 | 12.0× | 20,714 | 1,726 | `pattern_text` | `Node shutting down with reason BuildComplete and exception:\s*` | `dotnet_repeat_unicode_005` | `1218a197b79a1f7f` | Open |
| 284 | 12.0× | 115,035 | 9,602 | `literal_dense` | `Executable doesn't exist\|could not determine executable to run\|\[cloudprober-internal-error\]` | `go_alternation_ascii_000` | `00cabb9a2b4f58f7` | Open |
| 285 | 11.9× | 267,051 | 22,376 | `unicode_prose` | `(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_000` | `052a1c932c833ec2` | Open |
| 286 | 11.9× | 267,050 | 22,376 | `unicode_prose` | `(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)\s*з\s*([\w?])` | `dotnet_nested_repeat_unicode_000` | `592ce8b761885b9e` | Open |
| 287 | 11.9× | 389,167 | 32,712 | `a_run_4096` | `(^\|[^0-9A-Za-z_])` | `go_alternation_unicode_anchored_000` | `1ecf34f6b53f68f1` | Open |
| 288 | 11.6× | 1,603 | 138 | `empty` | `torrents\.php\?id=([0-9]+)` | `dotnet_repeat_ascii_000` | `d78f03e70ebd1ad7` | Open |
| 289 | 11.6× | 15,478 | 1,340 | `pattern_text` | `[\"'].+?[\"']\|[^ ]+` | `dotnet_alternation_unicode_001` | `dc20cccc976d0500` | Open |
| 290 | 11.5× | 852,011 | 74,100 | `a_run_65536` | `(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_000` | `052a1c932c833ec2` | Open |
| 291 | 11.5× | 852,010 | 74,100 | `a_run_65536` | `(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)\s*з\s*([\w?])` | `dotnet_nested_repeat_unicode_000` | `592ce8b761885b9e` | Open |
| 292 | 11.4× | 372,779 | 32,628 | `alternating` | `(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_000` | `052a1c932c833ec2` | Open |
| 293 | 11.4× | 372,778 | 32,628 | `alternating` | `(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)\s*з\s*([\w?])` | `dotnet_nested_repeat_unicode_000` | `592ce8b761885b9e` | Open |
| 294 | 11.4× | 250,164 | 21,972 | `ascii_prose` | `(image/*\|audio/*\|video/*\|application/octet-stream\|multipart/form-data)` | `dotnet_alternation_ascii_000` | `99751256eaf34942` | Open |
| 295 | 11.4× | 254,252 | 22,332 | `unicode_prose` | `(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_000` | `09a2f449d4c09641` | Open |
| 296 | 11.4× | 254,252 | 22,332 | `unicode_prose` | `(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)\s*из\s*([\w?])` | `dotnet_nested_repeat_unicode_000` | `64cbddbee0f8ba7b` | Open |
| 297 | 11.4× | 249,643 | 21,972 | `ascii_prose` | `(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_000` | `052a1c932c833ec2` | Open |
| 298 | 11.4× | 249,642 | 21,972 | `ascii_prose` | `(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)\s*з\s*([\w?])` | `dotnet_nested_repeat_unicode_000` | `592ce8b761885b9e` | Open |
| 299 | 11.3× | 729,141 | 64,456 | `zero_run` | `(^\|[^0-9A-Za-z_])` | `go_alternation_unicode_anchored_000` | `1ecf34f6b53f68f1` | Open |
| 300 | 11.3× | 721,095 | 63,806 | `zero_run` | `\b\d{4}[-\s]?\d{4}[-\s]?\d{4}[-\s]?\d{4}\b` | `dotnet_repeat_unicode_anchored_003` | `f2c0371ddd5cbc30` | Open |
| 301 | 11.2× | 6,678 | 594 | `pattern_text` | `\b[a-z][a-z0-9]*(?:_[a-z0-9]+)+\b` | `go_nested_repeat_ascii_anchored_001` | `29f2739671e16800` | Open |
| 302 | 11.1× | 13,142 | 1,180 | `newline_run` | `\b(?:CUI\|CIF)\s*[:#]?\s*(?:RO)?\d{2,10}\b` | `go_alternation_unicode_anchored_003` | `d8f19cbbd7f51497` | Open |
| 303 | 11.1× | 13,142 | 1,180 | `zero_run` | `\b(?:CUI\|CIF)\s*[:#]?\s*(?:RO)?\d{2,10}\b` | `go_alternation_unicode_anchored_003` | `d8f19cbbd7f51497` | Open |
| 304 | 11.1× | 106,539 | 9,588 | `newline_run` | `(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_000` | `052a1c932c833ec2` | Open |
| 305 | 11.1× | 106,539 | 9,588 | `space_run` | `(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_000` | `052a1c932c833ec2` | Open |
| 306 | 11.1× | 106,539 | 9,588 | `zero_run` | `(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_000` | `052a1c932c833ec2` | Open |
| 307 | 11.1× | 106,538 | 9,588 | `newline_run` | `(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)\s*з\s*([\w?])` | `dotnet_nested_repeat_unicode_000` | `592ce8b761885b9e` | Open |
| 308 | 11.1× | 106,538 | 9,588 | `space_run` | `(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)\s*з\s*([\w?])` | `dotnet_nested_repeat_unicode_000` | `592ce8b761885b9e` | Open |
| 309 | 11.1× | 106,538 | 9,588 | `zero_run` | `(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)\s*з\s*([\w?])` | `dotnet_nested_repeat_unicode_000` | `592ce8b761885b9e` | Open |
| 310 | 11.1× | 403,376 | 36,309 | `ascii_prose` | `(--\|#\|\\\|mysqldump\|SHOW CREATE)[^\n]*\n` | `go_alternation_unicode_000` | `e6f57c9bfa93daa8` | Open |
| 311 | 11.1× | 106,513 | 9,588 | `literal_dense` | `(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_000` | `052a1c932c833ec2` | Open |
| 312 | 11.1× | 106,512 | 9,588 | `literal_dense` | `(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)\s*з\s*([\w?])` | `dotnet_nested_repeat_unicode_000` | `592ce8b761885b9e` | Open |
| 313 | 11.1× | 13,142 | 1,186 | `space_run` | `\b(?:CUI\|CIF)\s*[:#]?\s*(?:RO)?\d{2,10}\b` | `go_alternation_unicode_anchored_003` | `d8f19cbbd7f51497` | Open |
| 314 | 11.1× | 106,604 | 9,624 | `literal_sparse` | `(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_000` | `052a1c932c833ec2` | Open |
| 315 | 11.1× | 106,603 | 9,624 | `literal_sparse` | `(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)\s*з\s*([\w?])` | `dotnet_nested_repeat_unicode_000` | `592ce8b761885b9e` | Open |
| 316 | 10.8× | 26,932 | 2,496 | `pattern_text` | `(?i)\b(GET\|POST\|PUT\|PATCH\|DELETE)\s*[:\-]?\s+(/[A-Za-z0-9_\-{}:./]*)` | `go_alternation_unicode_anchored_002` | `0a770e70ba0306e3` | Open |
| 317 | 10.7× | 313,876 | 29,261 | `ascii_prose` | `(?i)(password\|secret\|token)\s*[:=]\s*\S+` | `go_alternation_unicode_000` | `4c3b2e61d351a44a` | Open |
| 318 | 10.7× | 53,291 | 4,980 | `a_run_4096` | `(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_000` | `052a1c932c833ec2` | Open |
| 319 | 10.7× | 53,290 | 4,980 | `a_run_4096` | `(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)\s*з\s*([\w?])` | `dotnet_nested_repeat_unicode_000` | `592ce8b761885b9e` | Open |
| 320 | 10.6× | 3,753,687 | 353,028 | `newline_run` | `^\s*\|[\s-]*$` | `dotnet_alternation_unicode_anchored_002` | `42fa38e9243d3f66` | Open |
| 321 | 10.6× | 3,753,687 | 353,028 | `space_run` | `^\s*\|[\s-]*$` | `dotnet_alternation_unicode_anchored_002` | `42fa38e9243d3f66` | Open |
| 322 | 10.6× | 232,263 | 21,872 | `ascii_prose` | `active\|pending` | `go_alternation_ascii_000` | `41d122553d4167e0` | Open |
| 323 | 10.6× | 786,476 | 74,100 | `a_run_65536` | `(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_000` | `09a2f449d4c09641` | Open |
| 324 | 10.6× | 786,476 | 74,100 | `a_run_65536` | `(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)\s*из\s*([\w?])` | `dotnet_nested_repeat_unicode_000` | `64cbddbee0f8ba7b` | Open |
| 325 | 10.6× | 185,511 | 17,519 | `literal_sparse` | `(?:\\\|\/\|^)(?:extras\|extrafanart\|behind the scenes\|deleted scenes\|featurettes\|interviews\|other\|scenes\|samples\|shorts\|trailers\|theme[-_. ]music\|backdrops)(?:\\\|\` … | `dotnet_alternation_ascii_anchored_001` | `0fd11831d2d1d448` | Open |
| 326 | 10.6× | 73,895 | 7,004 | `a_run_65536` | `<(movie\|tvshow\|episodedetails\|artist\|album\|musicvideo)>` | `dotnet_alternation_ascii_000` | `57a65cba0420ce7a` | Open |
| 327 | 10.5× | 8,556 | 811 | `pattern_text` | `__(?:[^_\\\n]\|\\.)*__` | `go_alternation_unicode_001` | `2f563f26daa69eb8` | Open |
| 328 | 10.5× | 344,108 | 32,628 | `alternating` | `(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_000` | `09a2f449d4c09641` | Open |
| 329 | 10.5× | 344,108 | 32,628 | `alternating` | `(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)\s*из\s*([\w?])` | `dotnet_nested_repeat_unicode_000` | `64cbddbee0f8ba7b` | Open |
| 330 | 10.5× | 230,444 | 21,972 | `ascii_prose` | `(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_000` | `09a2f449d4c09641` | Open |
| 331 | 10.5× | 230,444 | 21,972 | `ascii_prose` | `(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)\s*из\s*([\w?])` | `dotnet_nested_repeat_unicode_000` | `64cbddbee0f8ba7b` | Open |
| 332 | 10.5× | 4,414 | 421 | `pattern_text` | `\b(?:sk\|rk)-(?:proj-)?[A-Za-z0-9_-]{16,}\b` | `go_alternation_ascii_anchored_001` | `90516998153e509d` | Open |
| 333 | 10.5× | 6,658 | 637 | `pattern_text` | `<link\s+rel="preload"(\s+id="(?<group>[^"]+)")?\s*[/]?>` | `dotnet_nested_repeat_unicode_001` | `0888dbd7acba8cf5` | Open |
| 334 | 10.4× | 2,323,499 | 222,514 | `alternating` | `\b([A-Z0-9_]+)_\b` | `dotnet_repeat_ascii_anchored_001` | `898bb24d75396f7f` | Open |
| 335 | 10.4× | 99,866 | 9,566 | `literal_dense` | `(?s)not found:\|could not determine executable` | `go_alternation_ascii_000` | `207119c4e9a03ce0` | Open |
| 336 | 10.4× | 9,138 | 877 | `pattern_text` | `\*(?:[^*\\\n]\|\\.)*\*` | `go_alternation_unicode_001` | `fdc7325d33029e25` | Open |
| 337 | 10.3× | 171,306 | 16,567 | `ascii_prose` | `\.(el\|fc\|rf)(\d*)` | `go_alternation_unicode_001` | `bc2c725cef7e7cbd` | Open |
| 338 | 10.3× | 98,348 | 9,588 | `newline_run` | `(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_000` | `09a2f449d4c09641` | Open |
| 339 | 10.3× | 98,348 | 9,588 | `space_run` | `(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_000` | `09a2f449d4c09641` | Open |
| 340 | 10.3× | 98,348 | 9,588 | `zero_run` | `(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_000` | `09a2f449d4c09641` | Open |
| 341 | 10.3× | 98,348 | 9,588 | `newline_run` | `(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)\s*из\s*([\w?])` | `dotnet_nested_repeat_unicode_000` | `64cbddbee0f8ba7b` | Open |
| 342 | 10.3× | 98,348 | 9,588 | `space_run` | `(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)\s*из\s*([\w?])` | `dotnet_nested_repeat_unicode_000` | `64cbddbee0f8ba7b` | Open |
| 343 | 10.3× | 98,348 | 9,588 | `zero_run` | `(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)\s*из\s*([\w?])` | `dotnet_nested_repeat_unicode_000` | `64cbddbee0f8ba7b` | Open |
| 344 | 10.3× | 98,324 | 9,588 | `literal_dense` | `(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_000` | `09a2f449d4c09641` | Open |
| 345 | 10.3× | 98,324 | 9,588 | `literal_dense` | `(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)\s*из\s*([\w?])` | `dotnet_nested_repeat_unicode_000` | `64cbddbee0f8ba7b` | Open |
| 346 | 10.2× | 98,408 | 9,624 | `literal_sparse` | `(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_000` | `09a2f449d4c09641` | Open |
| 347 | 10.2× | 98,408 | 9,624 | `literal_sparse` | `(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)\s*из\s*([\w?])` | `dotnet_nested_repeat_unicode_000` | `64cbddbee0f8ba7b` | Open |
| 348 | 10.2× | 7,057 | 691 | `pattern_text` | `xmlns="[^"]*"\s*` | `dotnet_repeat_unicode_005` | `a2311f4fcb7a0beb` | Open |
| 349 | 10.2× | 16,255,926 | 1,597,532 | `alternating` | `[\\/,\|~_-]+\s*\|\s*[\\/,\|~_-]+` | `dotnet_alternation_unicode_001` | `5de7d8b4be4e7e8f` | Open |
| 350 | 10.2× | 1,016,471 | 99,963 | `a_run_65536` | `\b(go (test\|build\|vet\|run\|mod\|get\|install\|generate\|work\|clean)\|brew (install\|upgrade\|uninstall\|reinstall\|tap)\|golangci-lint\|gofmt\|pytest\|python3? -m\|uv (run\|pip` … | `go_alternation_ascii_anchored_001` | `9d2b9d5fe029d5e2` | Open |
| 351 | 10.2× | 171,238 | 16,855 | `unicode_prose` | `(?:(?:TV-)\|(?:ТВ-))(\d+)` | `dotnet_alternation_unicode_000` | `42682475e8dcc495` | Open |
| 352 | 10.1× | 145,474 | 14,431 | `literal_sparse` | `\b(go (test\|build\|vet\|run\|mod\|get\|install\|generate\|work\|clean)\|brew (install\|upgrade\|uninstall\|reinstall\|tap)\|golangci-lint\|gofmt\|pytest\|python3? -m\|uv (run\|pip` … | `go_alternation_ascii_anchored_001` | `9d2b9d5fe029d5e2` | Open |
| 353 | 9.95× | 32,423 | 3,260 | `alternating` | `<(movie\|tvshow\|episodedetails\|artist\|album\|musicvideo)>` | `dotnet_alternation_ascii_000` | `57a65cba0420ce7a` | Open |
| 354 | 9.88× | 49,196 | 4,980 | `a_run_4096` | `(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_000` | `09a2f449d4c09641` | Open |
| 355 | 9.88× | 49,196 | 4,980 | `a_run_4096` | `(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)\s*из\s*([\w?])` | `dotnet_nested_repeat_unicode_000` | `64cbddbee0f8ba7b` | Open |
| 356 | 9.81× | 418,170 | 42,618 | `unicode_prose` | `(\.\d{7})\d+` | `dotnet_repeat_unicode_000` | `df38c9efab4d0bc2` | Open |
| 357 | 9.81× | 215,637 | 21,981 | `ascii_prose` | `(Dual\|[Nn]acional\|[Dd]ublado)` | `dotnet_alternation_ascii_000` | `0f886f2f54607566` | Open |
| 358 | 9.79× | 9,302 | 950 | `pattern_text` | `(--username\|--password) [^ ]*` | `go_alternation_unicode_000` | `23f9efdbbb7feef7` | Open |
| 359 | 9.72× | 622,797 | 64,090 | `space_run` | `(?m)^(\s*--.*\|\s*)$` | `go_alternation_unicode_anchored_002` | `612c3770aa230a87` | Open |
| 360 | 9.60× | 210,955 | 21,972 | `ascii_prose` | `^(season (?<season>\d+))\|(?<specials>specials)` | `dotnet_alternation_unicode_anchored_001` | `a5f43e7aa12a0e9b` | Open |
| 361 | 9.60× | 12,672,209 | 1,319,992 | `ascii_prose` | `[\"'].+?[\"']\|[^ ]+` | `dotnet_alternation_unicode_001` | `dc20cccc976d0500` | Open |
| 362 | 9.54× | 6,040 | 633 | `pattern_text` | `https?://\S*?code-analysis/quality-rules/[^\s)]+` | `dotnet_repeat_unicode_006` | `ed7e452e7f3d1e43` | Open |
| 363 | 9.51× | 1,417,988 | 149,101 | `ascii_prose` | `(?i)\b(GET\|POST\|PUT\|PATCH\|DELETE)\s*[:\-]?\s+(/[A-Za-z0-9_\-{}:./]*)` | `go_alternation_unicode_anchored_002` | `0a770e70ba0306e3` | Open |
| 364 | 9.49× | 22,055 | 2,324 | `unicode_prose` | `<(movie\|tvshow\|episodedetails\|artist\|album\|musicvideo)>` | `dotnet_alternation_ascii_000` | `57a65cba0420ce7a` | Open |
| 365 | 9.48× | 6,154 | 649 | `pattern_text` | `(nzbdrone\|sonarr)_backup_(v[0-9.]+_)?[._0-9]+\.zip` | `dotnet_nested_repeat_ascii_000` | `b32b698a1d3e5ea2` | Open |
| 366 | 9.46× | 10,251,096 | 1,083,446 | `unicode_prose` | `[\"'].+?[\"']\|[^ ]+` | `dotnet_alternation_unicode_001` | `dc20cccc976d0500` | Open |
| 367 | 9.46× | 127,639 | 13,499 | `space_run` | `\b(go (test\|build\|vet\|run\|mod\|get\|install\|generate\|work\|clean)\|brew (install\|upgrade\|uninstall\|reinstall\|tap)\|golangci-lint\|gofmt\|pytest\|python3? -m\|uv (run\|pip` … | `go_alternation_ascii_anchored_001` | `9d2b9d5fe029d5e2` | Open |
| 368 | 9.45× | 21,767 | 2,304 | `ascii_prose` | `<(movie\|tvshow\|episodedetails\|artist\|album\|musicvideo)>` | `dotnet_alternation_ascii_000` | `57a65cba0420ce7a` | Open |
| 369 | 9.41× | 7,190 | 764 | `a_run_4096` | `\b(?:CUI\|CIF)\s*[:#]?\s*(?:RO)?\d{2,10}\b` | `go_alternation_unicode_anchored_003` | `d8f19cbbd7f51497` | Open |
| 370 | 9.39× | 18,995,868 | 2,023,716 | `alternating` | `[\"'].+?[\"']\|[^ ]+` | `dotnet_alternation_unicode_001` | `dc20cccc976d0500` | Open |
| 371 | 9.38× | 6,220 | 663 | `ascii_prose` | `^[^.]+\.dkr[.-]ecr(?:-fips)?\.([^.]+)\.(?:amazonaws\.com(?:\.cn)?\|sc2s\.sgov\.gov\|c2s\.ic\.gov\|on\.aws)$` | `go_alternation_unicode_anchored_001` | `3490a27f4de82d3a` | Open |
| 372 | 9.36× | 4,239 | 453 | `pattern_text` | `\b(?:wrk\|ses\|run)_[A-Za-z0-9_-]+\b` | `go_alternation_ascii_anchored_001` | `41806fbb524a677d` | Open |
| 373 | 9.32× | 7,825 | 840 | `pattern_text` | `_(?:[^_\\\n]\|\\.)*_` | `go_alternation_unicode_001` | `70b86ea6efa29e8a` | Open |
| 374 | 9.32× | 7,825 | 840 | `pattern_text` | `~(?:[^~\\\n]\|\\.)*~` | `go_alternation_unicode_001` | `ec0905d6986df19d` | Open |
| 375 | 9.28× | 7,560 | 815 | `pattern_text` | `converting[^\n]* method ([^\n]+)\n` | `dotnet_repeat_unicode_005` | `6bfba1110695a9f3` | Open |
| 376 | 9.22× | 5,393 | 585 | `pattern_text` | `\b[A-Z][A-Z0-9]{2,}(?:_[A-Z0-9]+)*\b` | `go_nested_repeat_ascii_anchored_001` | `71e6c65ba3730f8d` | Open |
| 377 | 9.18× | 3,012 | 328 | `alternating` | `^\s*async\s+\([^)]*\)\s*=>` | `dotnet_repeat_unicode_anchored_001` | `4f4d8f9d7f0053ae` | Open |
| 378 | 9.18× | 3,029 | 330 | `alternating` | `(?i)^\s*["']?(name\|displayName\|version\|author)["']?\s*:\s*(.*?)\s*,?\s*$` | `go_alternation_unicode_anchored_001` | `0af0bf33b7f38008` | Open |
| 379 | 9.16× | 7,847 | 857 | `pattern_text` | `\?api-version=[^&]+[&]*` | `dotnet_repeat_unicode_004` | `0bb269da73d83703` | Open |
| 380 | 9.13× | 93,003 | 10,191 | `literal_sparse` | `^sqlite://file:.+\?.*&?mode=memory($\|&.*)\|sqlite://(file:)?:memory:\?.*$\|^(:memory:\|memory)$` | `go_alternation_unicode_anchored_004` | `00bd71aca62f2635` | Open |
| 381 | 9.11× | 3,007 | 330 | `alternating` | `^\<a +(?:name\|id)=\"([\w \-\.]+)\" *\>$` | `dotnet_alternation_unicode_anchored_000` | `0f877d9b66791c74` | Open |
| 382 | 9.07× | 152,191 | 16,783 | `unicode_prose` | `\b(espa[ñn]ol\|spanish\|castellano\|spa)\b` | `dotnet_alternation_unicode_anchored_001` | `e40bff71591b2dc0` | Open |
| 383 | 9.04× | 3,000 | 332 | `alternating` | `\[(\d{4})\]$` | `dotnet_repeat_unicode_anchored_004` | `ffa60dc928fe0812` | Open |
| 384 | 9.04× | 3,000 | 332 | `alternating` | `\(\d{4}\)$` | `dotnet_repeat_unicode_anchored_005` | `573b5cba01912312` | Open |
| 385 | 8.90× | 569,776 | 64,044 | `literal_dense` | `(?i)(?:^\|\s)CYCLE` | `go_alternation_unicode_anchored_003` | `25fa015669342b2b` | Open |
| 386 | 8.85× | 3,027 | 342 | `alternating` | `^[0-9a-zA-Z]+=[0-9a-zA-Z]+(:[0-9a-zA-Z]+=[0-9a-zA-Z]+)*$` | `go_nested_repeat_ascii_anchored_001` | `2aedfcbc57f13a1a` | Open |
| 387 | 8.83× | 3,021 | 342 | `alternating` | `^[0-9a-f]+\.[0-9]+$` | `dotnet_repeat_ascii_anchored_000` | `2a2547b330f6ab11` | Open |
| 388 | 8.74× | 7,008 | 802 | `pattern_text` | `\b(?:[0-9A-Fa-f]{2}[:-]){5}(?:[0-9A-Fa-f]{2}\|[0-9A-Fa-f]{1,2})\b` | `dotnet_nested_repeat_ascii_anchored_000` | `187521e2bf67c9b0` | Open |
| 389 | 8.64× | 553,427 | 64,039 | `literal_dense` | `personal.[nusi]` | `go_class_unicode_000` | `14604cedaed1aa26` | Open |
| 390 | 8.61× | 107,793 | 12,523 | `unicode_prose` | `\b(?:19\|20\|21)\d{2}\b` | `dotnet_alternation_unicode_anchored_001` | `79088155b7a24482` | Open |
| 391 | 8.54× | 1,901,061 | 222,514 | `alternating` | `\b(?:[0-9A-Fa-f]{2}[:-]){5}(?:[0-9A-Fa-f]{2}\|[0-9A-Fa-f]{1,2})\b` | `dotnet_nested_repeat_ascii_anchored_000` | `187521e2bf67c9b0` | Open |
| 392 | 8.53× | 4,335,720 | 508,266 | `a_run_65536` | `\b([a-f0-9]+)\b` | `dotnet_repeat_ascii_anchored_001` | `1772fb249470fa29` | Open |
| 393 | 8.51× | 576,007 | 67,725 | `unicode_prose` | `[0-9]{2}[0-9]+[ip]` | `dotnet_repeat_ascii_000` | `e8b8b31d4f3e7563` | Open |
| 394 | 8.49× | 542,056 | 63,850 | `literal_dense` | `\b([a-f0-9]+)\b` | `dotnet_repeat_ascii_anchored_001` | `1772fb249470fa29` | Open |
| 395 | 8.49× | 542,056 | 63,850 | `zero_run` | `\b([a-f0-9]+)\b` | `dotnet_repeat_ascii_anchored_001` | `1772fb249470fa29` | Open |
| 396 | 8.44× | 271,080 | 32,106 | `a_run_4096` | `\b([a-f0-9]+)\b` | `dotnet_repeat_ascii_anchored_001` | `1772fb249470fa29` | Open |
| 397 | 8.29× | 184,628 | 22,260 | `unicode_prose` | `(image/*\|audio/*\|video/*\|application/octet-stream\|multipart/form-data)` | `dotnet_alternation_ascii_000` | `99751256eaf34942` | Open |
| 398 | 8.28× | 3,030 | 366 | `alternating` | `` ^[a-zA-Z0-9.!#$%&'*+-/=?^_`{\|}~]*@[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?(?:\.[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)*$ `` | `go_nested_repeat_ascii_anchored_001` | `a2da1d4eb4808185` | Open |
| 399 | 8.27× | 3,028 | 366 | `alternating` | `^([\w\.\-]+)@([\w\-]+)((\.(\w){2,3})+)$` | `dotnet_nested_repeat_unicode_anchored_000` | `f5d837c055777f5f` | Open |
| 400 | 8.25× | 24,367 | 2,952 | `a_run_256` | `(^\|[^0-9A-Za-z_])` | `go_alternation_unicode_anchored_000` | `1ecf34f6b53f68f1` | Open |
| 401 | 8.24× | 3,017 | 366 | `alternating` | `^\w+-az\w+$` | `dotnet_repeat_unicode_anchored_001` | `9d8abdd451e878d5` | Open |
| 402 | 8.24× | 3,017 | 366 | `alternating` | `^\w+-azurerm\w+$` | `dotnet_repeat_unicode_anchored_001` | `8065024e55be3e88` | Open |
| 403 | 8.23× | 23,200,699 | 2,818,360 | `a_run_65536` | `[A-Za-z_][A-Za-z0-9_]*(?:\.[A-Za-z_][A-Za-z0-9_]*)*` | `go_nested_repeat_ascii_000` | `1903e1dfed7ec64b` | Open |
| 404 | 8.23× | 2,901,631 | 352,654 | `literal_sparse` | `[A-Za-z_][A-Za-z0-9_]*(?:\.[A-Za-z_][A-Za-z0-9_]*)*` | `go_nested_repeat_ascii_000` | `1903e1dfed7ec64b` | Open |
| 405 | 8.23× | 2,900,923 | 352,568 | `literal_dense` | `[A-Za-z_][A-Za-z0-9_]*(?:\.[A-Za-z_][A-Za-z0-9_]*)*` | `go_nested_repeat_ascii_000` | `1903e1dfed7ec64b` | Open |
| 406 | 8.22× | 1,450,939 | 176,440 | `a_run_4096` | `[A-Za-z_][A-Za-z0-9_]*(?:\.[A-Za-z_][A-Za-z0-9_]*)*` | `go_nested_repeat_ascii_000` | `1903e1dfed7ec64b` | Open |
| 407 | 8.22× | 64,151 | 7,803 | `a_run_4096` | `\b(go (test\|build\|vet\|run\|mod\|get\|install\|generate\|work\|clean)\|brew (install\|upgrade\|uninstall\|reinstall\|tap)\|golangci-lint\|gofmt\|pytest\|python3? -m\|uv (run\|pip` … | `go_alternation_ascii_anchored_001` | `9d2b9d5fe029d5e2` | Open |
| 408 | 8.09× | 91,579 | 11,320 | `a_run_256` | `[A-Za-z_][A-Za-z0-9_]*(?:\.[A-Za-z_][A-Za-z0-9_]*)*` | `go_nested_repeat_ascii_000` | `1903e1dfed7ec64b` | Open |
| 409 | 8.04× | 2,669 | 332 | `literal_sparse` | `/documents/(?<documentIndex>\d*)/sentences/(?<sentenceIndex>\d*)/assessments/(?<assessmentIndex>\d*)$` | `dotnet_repeat_unicode_anchored_004` | `226f24c28167a5c0` | Open |
| 410 | 8.01× | 9,504 | 1,186 | `literal_dense` | `<(movie\|tvshow\|episodedetails\|artist\|album\|musicvideo)>` | `dotnet_alternation_ascii_000` | `57a65cba0420ce7a` | Open |
| 411 | 8.01× | 5,207 | 650 | `pattern_text` | `Volume\s+path:\s*([A-Z]:)\\?\s` | `dotnet_repeat_unicode_005` | `044e3f105da5d2e4` | Open |
| 412 | 8.01× | 2,659 | 332 | `literal_dense` | `/documents/(?<documentIndex>\d*)/sentences/(?<sentenceIndex>\d*)/assessments/(?<assessmentIndex>\d*)$` | `dotnet_repeat_unicode_anchored_004` | `226f24c28167a5c0` | Open |
| 413 | 8.01× | 2,659 | 332 | `newline_run` | `/documents/(?<documentIndex>\d*)/sentences/(?<sentenceIndex>\d*)/assessments/(?<assessmentIndex>\d*)$` | `dotnet_repeat_unicode_anchored_004` | `226f24c28167a5c0` | Open |
| 414 | 8.01× | 2,659 | 332 | `space_run` | `/documents/(?<documentIndex>\d*)/sentences/(?<sentenceIndex>\d*)/assessments/(?<assessmentIndex>\d*)$` | `dotnet_repeat_unicode_anchored_004` | `226f24c28167a5c0` | Open |
| 415 | 7.96× | 589,876 | 74,100 | `a_run_65536` | `(image/*\|audio/*\|video/*\|application/octet-stream\|multipart/form-data)` | `dotnet_alternation_ascii_000` | `99751256eaf34942` | Open |
| 416 | 7.95× | 9,383 | 1,180 | `space_run` | `<(movie\|tvshow\|episodedetails\|artist\|album\|musicvideo)>` | `dotnet_alternation_ascii_000` | `57a65cba0420ce7a` | Open |
| 417 | 7.94× | 9,419 | 1,186 | `literal_sparse` | `<(movie\|tvshow\|episodedetails\|artist\|album\|musicvideo)>` | `dotnet_alternation_ascii_000` | `57a65cba0420ce7a` | Open |
| 418 | 7.91× | 9,383 | 1,186 | `newline_run` | `<(movie\|tvshow\|episodedetails\|artist\|album\|musicvideo)>` | `dotnet_alternation_ascii_000` | `57a65cba0420ce7a` | Open |
| 419 | 7.91× | 9,383 | 1,186 | `zero_run` | `<(movie\|tvshow\|episodedetails\|artist\|album\|musicvideo)>` | `dotnet_alternation_ascii_000` | `57a65cba0420ce7a` | Open |
| 420 | 7.91× | 258,100 | 32,628 | `alternating` | `(image/*\|audio/*\|video/*\|application/octet-stream\|multipart/form-data)` | `dotnet_alternation_ascii_000` | `99751256eaf34942` | Open |
| 421 | 7.88× | 452,235 | 57,404 | `unicode_prose` | ` \d+(\.\d +) +  ` | `dotnet_repeat_unicode_001` | `f4f2f203dda143e3` | Open |
| 422 | 7.88× | 5,828 | 740 | `pattern_text` | `\[remote\s+\"(.+)?\"\]` | `dotnet_nested_repeat_unicode_001` | `2874dd9a650dc244` | Open |
| 423 | 7.87× | 6,006 | 763 | `pattern_text` | `(nzbdrone\|radarr)_backup_v?[._0-9]+\.zip` | `dotnet_alternation_ascii_000` | `e8b54cf501c7bb0e` | Open |
| 424 | 7.82× | 1,181,407 | 151,102 | `unicode_prose` | `(?i)(password\|passwd\|pwd\|secret\|token\|api[_-]?key\|db[_-]?cred)` | `go_alternation_unicode_000` | `9ffd7124a5450da5` | Open |
| 425 | 7.79× | 447,101 | 57,404 | `unicode_prose` | `(?<major>\d+)\.(?<minor>\d+)\.(?<patch>\d+\|x)` | `dotnet_alternation_unicode_000` | `a3cf9157fcdb0fc0` | Open |
| 426 | 7.79× | 447,101 | 57,404 | `unicode_prose` | `(\d\.\d+)(?:\.\d+\|[a-z]+\d)` | `go_alternation_unicode_000` | `b81d50d9f705c7c7` | Open |
| 427 | 7.79× | 447,087 | 57,404 | `unicode_prose` | `\d+(\.\d+)+` | `dotnet_nested_repeat_unicode_000` | `b0e173274f5ede81` | Open |
| 428 | 7.70× | 73,780 | 9,588 | `newline_run` | `(image/*\|audio/*\|video/*\|application/octet-stream\|multipart/form-data)` | `dotnet_alternation_ascii_000` | `99751256eaf34942` | Open |
| 429 | 7.70× | 73,780 | 9,588 | `space_run` | `(image/*\|audio/*\|video/*\|application/octet-stream\|multipart/form-data)` | `dotnet_alternation_ascii_000` | `99751256eaf34942` | Open |
| 430 | 7.70× | 73,780 | 9,588 | `zero_run` | `(image/*\|audio/*\|video/*\|application/octet-stream\|multipart/form-data)` | `dotnet_alternation_ascii_000` | `99751256eaf34942` | Open |
| 431 | 7.69× | 491,758 | 63,974 | `literal_dense` | `https?://[^\s]+` | `dotnet_repeat_unicode_006` | `193429109cf62895` | Open |
| 432 | 7.61× | 73,895 | 9,710 | `literal_sparse` | `(image/*\|audio/*\|video/*\|application/octet-stream\|multipart/form-data)` | `dotnet_alternation_ascii_000` | `99751256eaf34942` | Open |
| 433 | 7.57× | 134,071 | 17,713 | `literal_sparse` | `(?i)^class$\|transition` | `go_alternation_unicode_anchored_004` | `9b397c799e57c44b` | Open |
| 434 | 7.50× | 294,760 | 39,279 | `unicode_prose` | `(?i)^class$\|transition` | `go_alternation_unicode_anchored_004` | `9b397c799e57c44b` | Open |
| 435 | 7.48× | 983,117 | 131,439 | `a_run_65536` | `(?i)^class$\|transition` | `go_alternation_unicode_anchored_004` | `9b397c799e57c44b` | Open |
| 436 | 7.45× | 430,157 | 57,711 | `alternating` | `(?i)^class$\|transition` | `go_alternation_unicode_anchored_004` | `9b397c799e57c44b` | Open |
| 437 | 7.45× | 163,612 | 21,972 | `ascii_prose` | `\b(?:(?<q480p>480p\|640x480\|848x480)\|(?<q576p>576p)\|(?<q720p>720p\|1280x720)\|(?<q1080p>1080p\|1920x1080))\b` | `dotnet_alternation_ascii_anchored_000` | `98c1e5fcf9d4c030` | Open |
| 438 | 7.45× | 2,993 | 402 | `alternating` | `(([0-9]+)x([0-9]+)[^0-9]*)$` | `dotnet_repeat_unicode_anchored_000` | `7cd86f21a5b269dc` | Open |
| 439 | 7.41× | 36,916 | 4,980 | `a_run_4096` | `(image/*\|audio/*\|video/*\|application/octet-stream\|multipart/form-data)` | `dotnet_alternation_ascii_000` | `99751256eaf34942` | Open |
| 440 | 7.37× | 123,757 | 16,783 | `unicode_prose` | `\.(el\|fc\|rf)(\d*)` | `go_alternation_unicode_001` | `bc2c725cef7e7cbd` | Open |
| 441 | 7.37× | 499,084 | 67,729 | `unicode_prose` | `(pi\|e)\s*(pi\|e)` | `dotnet_alternation_unicode_000` | `cda9eda0ca351f58` | Open |
| 442 | 7.33× | 5,280 | 720 | `pattern_text` | `\b([A-Z0-9_]+)_\b` | `dotnet_repeat_ascii_anchored_001` | `898bb24d75396f7f` | Open |
| 443 | 7.31× | 1,626,339 | 222,514 | `alternating` | `[ ]+(?:AKA\|\/)[ ]+` | `dotnet_alternation_ascii_000` | `c02551fe89aa4ab9` | Open |
| 444 | 7.28× | 74,144 | 10,190 | `literal_sparse` | `(?i)\b((REPACK))\b` | `go_class_unicode_anchored_000` | `a37aa53a97b8562c` | Open |
| 445 | 7.26× | 17,040 | 2,346 | `a_run_256` | `\b([a-f0-9]+)\b` | `dotnet_repeat_ascii_anchored_001` | `1772fb249470fa29` | Open |
| 446 | 7.20× | 3,707 | 515 | `pattern_text` | `\(.*?\)` | `dotnet_repeat_unicode_005` | `764b4be0af924845` | Open |
| 447 | 7.19× | 61,517 | 8,559 | `a_run_4096` | `(?i)^class$\|transition` | `go_alternation_unicode_anchored_004` | `9b397c799e57c44b` | Open |
| 448 | 7.16× | 8,430 | 1,178 | `pattern_text` | `^\s*((?<file>.*)\s?\((?<line>\d*)(,(?<column>\d*))?\) : )?(?<level>\w+) :? ?(?<number>[^:]*): (?<message>.*)$` | `dotnet_nested_repeat_unicode_anchored_001` | `0b4d6c526b2bce49` | Open |
| 449 | 7.15× | 5,598 | 783 | `pattern_text` | `api-version=[^&]*` | `dotnet_repeat_unicode_005` | `5251a098289c4981` | Open |
| 450 | 7.06× | 451,491 | 63,956 | `literal_dense` | `\b(?:CUI\|CIF)\s*[:#]?\s*(?:RO)?\d{2,10}\b` | `go_alternation_unicode_anchored_003` | `d8f19cbbd7f51497` | Open |
| 451 | 7.05× | 451,807 | 64,119 | `literal_dense` | `\b(?:19\|20\|21)\d{2}\b` | `dotnet_alternation_unicode_anchored_001` | `79088155b7a24482` | Open |
| 452 | 7.04× | 38,182 | 5,422 | `pattern_text` | `(?:\\\|\/\|^)(?:@eadir\|\.@__thumb\|plex versions\|\.[^\\/]+)(?:\\\|\/)` | `dotnet_alternation_unicode_anchored_001` | `80ee8cbda80fbd2e` | Open |
| 453 | 6.98× | 6,217 | 891 | `ascii_prose` | `^(.*?url)=(.*?)(?:;\|$)` | `dotnet_alternation_unicode_anchored_000` | `f75a9fc82e37bde6` | Open |
| 454 | 6.94× | 451,438 | 65,073 | `literal_dense` | `(?i)\b(monday\|tuesday\|wednesday\|thursday\|friday\|saturday\|sunday)\s+at\s+` | `dotnet_alternation_unicode_anchored_001` | `e8448155634a5931` | Open |
| 455 | 6.93× | 6,191 | 893 | `ascii_prose` | `^(.*)/transformations/(fpe\|tokenization)/([^/]*)$` | `go_alternation_unicode_anchored_000` | `e88183a6969ce308` | Open |
| 456 | 6.82× | 1,016,580 | 149,106 | `ascii_prose` | `[ ]+(?:AKA\|\/)[ ]+` | `dotnet_alternation_ascii_000` | `c02551fe89aa4ab9` | Open |
| 457 | 6.75× | 458,761 | 68,009 | `zero_run` | `\W\d+$` | `dotnet_repeat_unicode_anchored_004` | `07c8158cbf2b537b` | Open |
| 458 | 6.74× | 5,659 | 839 | `pattern_text` | `\brequires?\s+(elevated\|admin\|enterprise\|business\|workspace\|enterprise[\s_-]?tier)` | `go_alternation_unicode_anchored_002` | `04fc8e6a5dc8069b` | Open |
| 459 | 6.74× | 930 | 138 | `empty` | `/capitulo-(\d+)(-al-(\d+))?` | `dotnet_nested_repeat_unicode_001` | `69c1fa65f827f205` | Open |
| 460 | 6.64× | 6,347 | 956 | `pattern_text` | `(nonce-\|nonce=")[A-Za-z0-9+/=_-]+` | `go_alternation_ascii_000` | `2eccabe921e69e1a` | Open |
| 461 | 6.60× | 3,498 | 530 | `pattern_text` | `\s*\/\s*\)` | `dotnet_repeat_unicode_002` | `207fda9af10a6e17` | Open |
| 462 | 6.54× | 5,726 | 876 | `pattern_text` | ```` (?ms)```\s*yaml(.*?)``` ```` | `dotnet_repeat_unicode_005` | `ae61f8a5762edb95` | Open |
| 463 | 6.47× | 41,155 | 6,359 | `ascii_prose` | `/nodemode:(?<nodemode>[a-zA-Z0-9]+)(?:\s\|$)` | `dotnet_alternation_unicode_anchored_001` | `fce887a1955422ae` | Open |
| 464 | 6.45× | 6,570 | 1,018 | `pattern_text` | `\b(?:ERR\|ERROR\|ERRCODE)[_-][A-Z0-9_]{2,}\b` | `go_alternation_ascii_anchored_001` | `14596387b2624af9` | Open |
| 465 | 6.44× | 6,179 | 959 | `unicode_prose` | `Login to the dashboard at (?<url>.*)\s*$` | `dotnet_repeat_unicode_anchored_004` | `a8d570f5e9ad8031` | Open |
| 466 | 6.44× | 6,179 | 959 | `unicode_prose` | `Now listening on: (?<url>.*)\s*$` | `dotnet_repeat_unicode_anchored_004` | `28faa07e9d7982ff` | Open |
| 467 | 6.44× | 6,099 | 947 | `ascii_prose` | `Login to the dashboard at (?<url>.*)\s*$` | `dotnet_repeat_unicode_anchored_004` | `a8d570f5e9ad8031` | Open |
| 468 | 6.44× | 6,099 | 947 | `ascii_prose` | `Now listening on: (?<url>.*)\s*$` | `dotnet_repeat_unicode_anchored_004` | `28faa07e9d7982ff` | Open |
| 469 | 6.42× | 209,582 | 32,637 | `alternating` | `(?i)(alt-),` | `go_class_ascii_000` | `576a9f67ce31db21` | Open |
| 470 | 6.41× | 2,179 | 340 | `ascii_prose` | `^([\w\.\-]+)@([\w\-]+)((\.(\w){2,3})+)$` | `dotnet_nested_repeat_unicode_anchored_000` | `f5d837c055777f5f` | Open |
| 471 | 6.36× | 141,483 | 22,260 | `unicode_prose` | `\b(?:(?<q480p>480p\|640x480\|848x480)\|(?<q576p>576p)\|(?<q720p>720p\|1280x720)\|(?<q1080p>1080p\|1920x1080))\b` | `dotnet_alternation_ascii_anchored_000` | `98c1e5fcf9d4c030` | Open |
| 472 | 6.31× | 3,266 | 518 | `pattern_text` | `(uid\|gid\|groups)=\d+\([\w\-]+\)` | `go_alternation_unicode_000` | `58c9daca1210a490` | Open |
| 473 | 6.23× | 39,619 | 6,359 | `ascii_prose` | `/subscriptions/[^/]+/resourcegroups/([^?/]+)\?api-version` | `dotnet_repeat_unicode_004` | `f6dbd7d57c7d3ccd` | Open |
| 474 | 6.22× | 2,064 | 332 | `unicode_prose` | `\[(\d{4})\]$` | `dotnet_repeat_unicode_anchored_004` | `ffa60dc928fe0812` | Open |
| 475 | 6.22× | 2,064 | 332 | `unicode_prose` | `\(\d{4}\)$` | `dotnet_repeat_unicode_anchored_005` | `573b5cba01912312` | Open |
| 476 | 6.21× | 17,499,119 | 2,818,360 | `a_run_65536` | `[0-9a-zA-Z]+\|\%\|\+\|\-` | `go_alternation_ascii_000` | `aba0d3a0f7950faf` | Open |
| 477 | 6.21× | 2,188,805 | 352,654 | `literal_sparse` | `[0-9a-zA-Z]+\|\%\|\+\|\-` | `go_alternation_ascii_000` | `aba0d3a0f7950faf` | Open |
| 478 | 6.21× | 2,188,271 | 352,568 | `literal_dense` | `[0-9a-zA-Z]+\|\%\|\+\|\-` | `go_alternation_ascii_000` | `aba0d3a0f7950faf` | Open |
| 479 | 6.21× | 2,188,271 | 352,568 | `zero_run` | `[0-9a-zA-Z]+\|\%\|\+\|\-` | `go_alternation_ascii_000` | `aba0d3a0f7950faf` | Open |
| 480 | 6.20× | 1,094,639 | 176,440 | `a_run_4096` | `[0-9a-zA-Z]+\|\%\|\+\|\-` | `go_alternation_ascii_000` | `aba0d3a0f7950faf` | Open |
| 481 | 6.20× | 4,775 | 770 | `a_run_4096` | `<(movie\|tvshow\|episodedetails\|artist\|album\|musicvideo)>` | `dotnet_alternation_ascii_000` | `57a65cba0420ce7a` | Open |
| 482 | 6.16× | 2,044 | 332 | `ascii_prose` | `\[(\d{4})\]$` | `dotnet_repeat_unicode_anchored_004` | `ffa60dc928fe0812` | Open |
| 483 | 6.16× | 2,044 | 332 | `ascii_prose` | `\(\d{4}\)$` | `dotnet_repeat_unicode_anchored_005` | `573b5cba01912312` | Open |
| 484 | 6.13× | 69,359 | 11,320 | `a_run_256` | `[0-9a-zA-Z]+\|\%\|\+\|\-` | `go_alternation_ascii_000` | `aba0d3a0f7950faf` | Open |
| 485 | 6.12× | 9,402 | 1,537 | `pattern_text` | `(?i)\b(?:https?\|file)://\S+` | `go_alternation_unicode_anchored_002` | `524ee9eaec028bf8` | Open |
| 486 | 6.08× | 2,068 | 340 | `unicode_prose` | `(\r\n)+## Installer Hashes(\r\n.*)+$` | `dotnet_nested_repeat_unicode_anchored_001` | `fc00a3c0bda61817` | Open |
| 487 | 6.06× | 2,062 | 340 | `ascii_prose` | `` ^[a-zA-Z0-9.!#$%&'*+-/=?^_`{\|}~]*@[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?(?:\.[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)*$ `` | `go_nested_repeat_ascii_anchored_001` | `a2da1d4eb4808185` | Open |
| 488 | 6.06× | 9,290 | 1,534 | `pattern_text` | `^\s*\|[\s-]*$` | `dotnet_alternation_unicode_anchored_002` | `42fa38e9243d3f66` | Open |
| 489 | 6.06× | 914,995 | 151,090 | `unicode_prose` | `[ ]+(?:AKA\|\/)[ ]+` | `dotnet_alternation_ascii_000` | `c02551fe89aa4ab9` | Open |
| 490 | 6.02× | 131,592 | 21,872 | `ascii_prose` | `disabled\|pending-disabled` | `go_alternation_ascii_000` | `eff0f99589dd4515` | Open |
| 491 | 6.00× | 4,816 | 803 | `pattern_text` | `\[?SubsPlease\]?\s*` | `dotnet_repeat_unicode_002` | `5d9c9016c1e12fd5` | Open |
| 492 | 5.99× | 2,036 | 340 | `ascii_prose` | `(\r\n)+## Installer Hashes(\r\n.*)+$` | `dotnet_nested_repeat_unicode_anchored_001` | `fc00a3c0bda61817` | Open |
| 493 | 5.92× | 4,662 | 788 | `pattern_text` | `\bno\s+(?:argument\|parameter\|param\|filter\|identifier\|id)\b[^.\n]*\bprovided\b` | `go_alternation_unicode_anchored_002` | `79a80971cfc654f8` | Open |
| 494 | 5.88× | 3,961 | 674 | `pattern_text` | `"/(home\|Users)/(?<secret>[^/"]+?)(/\|$)` | `dotnet_alternation_unicode_anchored_001` | `bdc11831a178d862` | Open |
| 495 | 5.87× | 3,873 | 660 | `a_run_256` | `(?i)\bSIRET\s*[:#]?\s*\d{3}\s?\d{3}\s?\d{3}\s?(?:\d{5}\|\d{3}\s?\d{2})\b` | `go_alternation_unicode_anchored_002` | `3873ff3557462216` | Open |
| 496 | 5.83× | 96,568 | 16,567 | `ascii_prose` | `\b(?:Legendado\|Leg\|Dublado\|Dub\|[AÁ]udio)\b` | `dotnet_alternation_unicode_anchored_001` | `e5d41db3cafdd14a` | Open |
| 497 | 5.83× | 128,699 | 22,088 | `ascii_prose` | `` (?i)/\*![0-9]* *DEFINER *= *[^*]*\*/\|DEFINER *= *`[^`]*`@`[^`]*` `` | `go_alternation_unicode_002` | `712c7adf97e4f809` | Open |
| 498 | 5.83× | 2,056,544 | 353,028 | `zero_run` | `[A-Za-z0-9\-_/:\.]*` | `dotnet_repeat_ascii_000` | `9663ab6b3b7d6300` | Open |
| 499 | 5.81× | 2,052,448 | 353,028 | `literal_dense` | `[A-Za-z0-9\-_/:\.]*` | `dotnet_repeat_ascii_000` | `9663ab6b3b7d6300` | Open |
| 500 | 5.81× | 16,384,352 | 2,818,820 | `a_run_65536` | `[A-Za-z0-9\-_/:\.]*` | `dotnet_repeat_ascii_000` | `9663ab6b3b7d6300` | Open |
| 501 | 5.80× | 2,048,853 | 353,114 | `literal_sparse` | `[A-Za-z0-9\-_/:\.]*` | `dotnet_repeat_ascii_000` | `9663ab6b3b7d6300` | Open |
| 502 | 5.79× | 128,968 | 22,260 | `unicode_prose` | `` (?i)/\*![0-9]* *DEFINER *= *[^*]*\*/\|DEFINER *= *`[^`]*`@`[^`]*` `` | `go_alternation_unicode_002` | `712c7adf97e4f809` | Open |
| 503 | 5.79× | 1,024,352 | 176,900 | `a_run_4096` | `[A-Za-z0-9\-_/:\.]*` | `dotnet_repeat_ascii_000` | `9663ab6b3b7d6300` | Open |
| 504 | 5.78× | 393,263 | 67,984 | `zero_run` | `([a-z_][-a-z0-9._]*)$` | `dotnet_repeat_ascii_anchored_000` | `d683bc802145ab4f` | Open |
| 505 | 5.78× | 6,457 | 1,117 | `pattern_text` | `` (?i)/\*![0-9]* *DEFINER *= *[^*]*\*/\|DEFINER *= *`[^`]*`@`[^`]*` `` | `go_alternation_unicode_002` | `712c7adf97e4f809` | Open |
| 506 | 5.75× | 125,714 | 21,872 | `ascii_prose` | `docs\|examples` | `go_alternation_ascii_000` | `86d13ce5bc39d075` | Open |
| 507 | 5.68× | 2,056 | 362 | `unicode_prose` | `-$` | `go_assertion_ascii_anchored_001` | `07d01e07b497f174` | Open |
| 508 | 5.65× | 2,740,894 | 484,792 | `ascii_prose` | `(?is)(?:\btrue\b\|\bfalse\b)[\s)]*(?:=\|!=\|<>)\|(?:=\|!=\|<>)[\s(]*(?:\btrue\b\|\bfalse\b)` | `go_alternation_unicode_anchored_004` | `e3de0b2bad6c4270` | Open |
| 509 | 5.64× | 1,008,006 | 178,631 | `ascii_prose` | `(pi\|e)\s*(pi\|e)` | `dotnet_alternation_unicode_000` | `cda9eda0ca351f58` | Open |
| 510 | 5.62× | 2,036 | 362 | `ascii_prose` | `-$` | `go_assertion_ascii_anchored_001` | `07d01e07b497f174` | Open |
| 511 | 5.62× | 11,363,360 | 2,023,716 | `alternating` | `[a-zA-Z0-9-_]+={0,2}` | `dotnet_repeat_ascii_000` | `6a9b71f40d0952a5` | Open |
| 512 | 5.54× | 3,325 | 600 | `pattern_text` | `SHA-1 hash: ([0-9A-Z]+)` | `dotnet_repeat_ascii_000` | `05695f75836569af` | Open |
| 513 | 5.46× | 64,352 | 11,780 | `a_run_256` | `[A-Za-z0-9\-_/:\.]*` | `dotnet_repeat_ascii_000` | `9663ab6b3b7d6300` | Open |
| 514 | 5.44× | 2,258 | 415 | `unicode_prose` | `^([\w\.\-]+)@([\w\-]+)((\.(\w){2,3})+)$` | `dotnet_nested_repeat_unicode_anchored_000` | `f5d837c055777f5f` | Open |
| 515 | 5.43× | 2,669,132 | 491,537 | `literal_dense` | `\[?SubsPlease\]?\s*` | `dotnet_repeat_unicode_002` | `5d9c9016c1e12fd5` | Open |
| 516 | 5.34× | 342,002 | 64,105 | `literal_dense` | `(?i)(sk-[a-zA-Z0-9]{8,}\|sk_live_[a-zA-Z0-9]+\|Bearer\s+[a-zA-Z0-9._\-]+\|(?:key\|token)=[a-zA-Z0-9._\-]+)` | `go_alternation_unicode_000` | `bae33f2877b4e2f1` | Open |
| 517 | 5.33× | 4,772 | 896 | `unicode_prose` | `^.*(::)?(u\|ums\|ft\|oa\|exc\|exf)[+-]\d` | `dotnet_alternation_unicode_anchored_000` | `4f9c7f49588acb91` | Open |
| 518 | 5.33× | 339,926 | 63,826 | `literal_dense` | `(?is)\s+DISTSTYLE\s+(?:AUTO\|EVEN\|KEY\|ALL)\b` | `go_alternation_unicode_anchored_003` | `c2a4cbc5313435f5` | Open |
| 519 | 5.30× | 340,042 | 64,102 | `literal_dense` | `\b(part\|special\|edition\|christmas)\b\s?` | `dotnet_alternation_unicode_anchored_001` | `521af9eb8b408b10` | Open |
| 520 | 5.28× | 2,317 | 439 | `a_run_256` | `#define V8_BUILD_NUMBER (\d+)` | `dotnet_repeat_unicode_003` | `ed4827d0f9e2d0da` | Open |
| 521 | 5.28× | 2,687,048 | 509,369 | `a_run_65536` | `\b` | `go_assertion_ascii_anchored_002` | `09505e07b5de991b` | Open |
| 522 | 5.28× | 2,687,048 | 509,369 | `a_run_65536` | `(?i)\b` | `go_assertion_ascii_anchored_002` | `cb7b29ab035ac0ec` | Open |
| 523 | 5.27× | 335,926 | 63,794 | `newline_run` | `\b` | `go_assertion_ascii_anchored_002` | `09505e07b5de991b` | Open |
| 524 | 5.27× | 335,926 | 63,794 | `space_run` | `\b` | `go_assertion_ascii_anchored_002` | `09505e07b5de991b` | Open |
| 525 | 5.27× | 335,926 | 63,794 | `newline_run` | `(?i)\b` | `go_assertion_ascii_anchored_002` | `cb7b29ab035ac0ec` | Open |
| 526 | 5.27× | 335,926 | 63,794 | `space_run` | `(?i)\b` | `go_assertion_ascii_anchored_002` | `cb7b29ab035ac0ec` | Open |
| 527 | 5.24× | 4,672 | 891 | `ascii_prose` | `^.*(::)?(u\|ums\|ft\|oa\|exc\|exf)[+-]\d` | `dotnet_alternation_unicode_anchored_000` | `4f9c7f49588acb91` | Open |
| 528 | 5.23× | 98,421 | 18,804 | `a_run_65536` | `\+{2,}` | `dotnet_repeat_ascii_000` | `bd22182381786f56` | Open |
| 529 | 5.20× | 2,844 | 547 | `pattern_text` | `(?i)(password\|passwd\|pwd\|secret\|token\|api_key\|apikey\|access_token\|client_secret\|auth_token\|private_key)=[^&\s]+` | `go_alternation_unicode_000` | `95add066dde89123` | Open |
| 530 | 5.19× | 3,214 | 619 | `pattern_text` | `Show(?:Async)?<(?<dialogname>Dialog.*?_Dialog)>` | `dotnet_repeat_unicode_006` | `06dc6f714bd6e906` | Open |
| 531 | 5.19× | 14,615,465 | 2,818,360 | `a_run_65536` | `[a-zA-Z]+\|[0-9]+` | `go_alternation_ascii_000` | `bf7592e45893108f` | Open |
| 532 | 5.18× | 1,828,199 | 352,654 | `literal_sparse` | `[a-zA-Z]+\|[0-9]+` | `go_alternation_ascii_000` | `bf7592e45893108f` | Open |
| 533 | 5.18× | 1,827,753 | 352,568 | `literal_dense` | `[a-zA-Z]+\|[0-9]+` | `go_alternation_ascii_000` | `bf7592e45893108f` | Open |
| 534 | 5.18× | 914,345 | 176,440 | `a_run_4096` | `[a-zA-Z]+\|[0-9]+` | `go_alternation_ascii_000` | `bf7592e45893108f` | Open |
| 535 | 5.18× | 63,539 | 12,263 | `ascii_prose` | `ln -s\|<\(` | `go_alternation_ascii_000` | `774345350a4c9385` | Open |
| 536 | 5.17× | 336,149 | 64,976 | `literal_sparse` | `\b` | `go_assertion_ascii_anchored_002` | `09505e07b5de991b` | Open |
| 537 | 5.17× | 336,149 | 64,976 | `literal_sparse` | `(?i)\b` | `go_assertion_ascii_anchored_002` | `cb7b29ab035ac0ec` | Open |
| 538 | 5.17× | 335,862 | 64,921 | `literal_dense` | `\b` | `go_assertion_ascii_anchored_002` | `09505e07b5de991b` | Open |
| 539 | 5.17× | 335,862 | 64,921 | `literal_dense` | `(?i)\b` | `go_assertion_ascii_anchored_002` | `cb7b29ab035ac0ec` | Open |
| 540 | 5.17× | 335,944 | 64,953 | `zero_run` | `\b` | `go_assertion_ascii_anchored_002` | `09505e07b5de991b` | Open |
| 541 | 5.17× | 335,944 | 64,953 | `zero_run` | `(?i)\b` | `go_assertion_ascii_anchored_002` | `cb7b29ab035ac0ec` | Open |
| 542 | 5.13× | 1,872 | 365 | `literal_dense` | `\b((?:19\|20)\d{2})$` | `dotnet_alternation_unicode_anchored_001` | `ef8e2ac3db8a4b8a` | Open |
| 543 | 5.13× | 58,025 | 11,320 | `a_run_256` | `[a-zA-Z]+\|[0-9]+` | `go_alternation_ascii_000` | `bf7592e45893108f` | Open |
| 544 | 5.11× | 43,125 | 8,436 | `alternating` | `\+{2,}` | `dotnet_repeat_ascii_000` | `bd22182381786f56` | Open |
| 545 | 5.11× | 3,371 | 660 | `a_run_256` | `(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_000` | `052a1c932c833ec2` | Open |
| 546 | 5.11× | 3,370 | 660 | `a_run_256` | `(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)\s*з\s*([\w?])` | `dotnet_nested_repeat_unicode_000` | `592ce8b761885b9e` | Open |
| 547 | 5.07× | 2,105 | 415 | `unicode_prose` | `^\w+-az\w+$` | `dotnet_repeat_unicode_anchored_001` | `9d8abdd451e878d5` | Open |
| 548 | 5.07× | 2,105 | 415 | `unicode_prose` | `^\w+-azurerm\w+$` | `dotnet_repeat_unicode_anchored_001` | `8065024e55be3e88` | Open |
| 549 | 5.06× | 168,008 | 33,209 | `a_run_4096` | `\b` | `go_assertion_ascii_anchored_002` | `09505e07b5de991b` | Open |
| 550 | 5.06× | 168,008 | 33,209 | `a_run_4096` | `(?i)\b` | `go_assertion_ascii_anchored_002` | `cb7b29ab035ac0ec` | Open |
| 551 | 5.01× | 29,301 | 5,844 | `unicode_prose` | `\+{2,}` | `dotnet_repeat_ascii_000` | `bd22182381786f56` | Open |
| 552 | 5.01× | 28,917 | 5,772 | `ascii_prose` | `\+{2,}` | `dotnet_repeat_ascii_000` | `bd22182381786f56` | Open |
| 553 | 4.97× | 2,686,945 | 541,097 | `a_run_65536` | `  CHARSET \w+$ ` | `dotnet_repeat_unicode_anchored_005` | `04a8a002f9fd1c5d` | Open |
| 554 | 4.94× | 335,759 | 67,945 | `literal_dense` | `  CHARSET \w+$ ` | `dotnet_repeat_unicode_anchored_005` | `04a8a002f9fd1c5d` | Open |
| 555 | 4.94× | 336,128 | 68,043 | `literal_sparse` | `  CHARSET \w+$ ` | `dotnet_repeat_unicode_anchored_005` | `04a8a002f9fd1c5d` | Open |
| 556 | 4.91× | 167,905 | 34,217 | `a_run_4096` | `  CHARSET \w+$ ` | `dotnet_repeat_unicode_anchored_005` | `04a8a002f9fd1c5d` | Open |
| 557 | 4.91× | 37,424 | 7,627 | `literal_sparse` | `(?:sk-[a-zA-Z0-9_\-\^=]{20,}\|api-key-[a-zA-Z0-9_\-]{16,}\|AIza[0-9A-Za-z\-_]{35}\|ghp_[0-9A-Za-z]{36}\|github_pat_[0-9A-Za-z_]{22,}\|glpat-[0-9A-Za-z\-_]{20,}\|hf_[0` … | `go_alternation_unicode_002` | `b948e1fabe592ff6` | Open |
| 558 | 4.87× | 311,937 | 64,086 | `literal_dense` | `\b(?<rawhd>TrollHD\|RawHD\|1080i[-_. ]HDTV\|Raw[-_. ]HD\|MPEG[-_. ]?2)\b` | `dotnet_alternation_ascii_anchored_000` | `d30f24e8e7e9f440` | Open |
| 559 | 4.87× | 311,681 | 64,060 | `literal_dense` | `\b(5\d{2}\|429)\b` | `go_alternation_unicode_anchored_002` | `31a3c218f99ba526` | Open |
| 560 | 4.84× | 12,961 | 2,676 | `literal_dense` | `\+{2,}` | `dotnet_repeat_ascii_000` | `bd22182381786f56` | Open |
| 561 | 4.82× | 105,947 | 21,981 | `ascii_prose` | `(?i)\b((xvid\|[hx]\.?26[45]))\b` | `go_alternation_ascii_anchored_000` | `8fb89032a90976ed` | Open |
| 562 | 4.81× | 7,544,072 | 1,567,012 | `ascii_prose` | `[a-zA-Z0-9-_]+={0,2}` | `dotnet_repeat_ascii_000` | `6a9b71f40d0952a5` | Open |
| 563 | 4.78× | 3,259 | 682 | `pattern_text` | `<img\s[^>]*?>` | `dotnet_repeat_unicode_006` | `4e8ad396bcc47886` | Open |
| 564 | 4.75× | 3,245 | 683 | `pattern_text` | `(?<absolute>\{absolute(?:\:0+)?})` | `dotnet_nested_repeat_ascii_000` | `77849ab3b062ffdf` | Open |
| 565 | 4.72× | 3,116 | 660 | `a_run_256` | `(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_000` | `09a2f449d4c09641` | Open |
| 566 | 4.72× | 3,116 | 660 | `a_run_256` | `(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)\s*из\s*([\w?])` | `dotnet_nested_repeat_unicode_000` | `64cbddbee0f8ba7b` | Open |
| 567 | 4.71× | 5,242 | 1,114 | `pattern_text` | `\$\$\$[A-Za-z_][A-Za-z0-9_]*\|\$\$\$\|\$[A-Za-z_][A-Za-z0-9_]*` | `go_alternation_ascii_000` | `aaf0f8fc09720fd5` | Open |
| 568 | 4.70× | 8,807,406 | 1,872,184 | `alternating` | `[A-Za-z_][A-Za-z0-9_]*(?:\.[A-Za-z_][A-Za-z0-9_]*)*` | `go_nested_repeat_ascii_000` | `1903e1dfed7ec64b` | Open |
| 569 | 4.70× | 1,044,839 | 222,527 | `alternating` | `(?m)^(\s*--.*\|\s*)$` | `go_alternation_unicode_anchored_002` | `612c3770aa230a87` | Open |
| 570 | 4.68× | 103,768 | 22,160 | `unicode_prose` | `active\|pending` | `go_alternation_ascii_000` | `41d122553d4167e0` | Open |
| 571 | 4.66× | 12,521 | 2,685 | `literal_sparse` | `\+{2,}` | `dotnet_repeat_ascii_000` | `bd22182381786f56` | Open |
| 572 | 4.65× | 7,480 | 1,610 | `pattern_text` | `[a-zA-Z0-9-_]+={0,2}` | `dotnet_repeat_ascii_000` | `6a9b71f40d0952a5` | Open |
| 573 | 4.64× | 12,405 | 2,676 | `newline_run` | `\+{2,}` | `dotnet_repeat_ascii_000` | `bd22182381786f56` | Open |
| 574 | 4.64× | 12,405 | 2,676 | `space_run` | `\+{2,}` | `dotnet_repeat_ascii_000` | `bd22182381786f56` | Open |
| 575 | 4.64× | 12,405 | 2,676 | `zero_run` | `\+{2,}` | `dotnet_repeat_ascii_000` | `bd22182381786f56` | Open |
| 576 | 4.62× | 32,378 | 7,013 | `a_run_65536` | `\b(H\.?264)\b` | `dotnet_repeat_ascii_anchored_001` | `cc2f9817cd6f4f1f` | Open |
| 577 | 4.62× | 32,378 | 7,013 | `a_run_65536` | `\b(H\.?265)\b` | `dotnet_repeat_ascii_anchored_001` | `5908a220184b8dde` | Open |
| 578 | 4.59× | 101,715 | 22,160 | `unicode_prose` | `docs\|examples` | `go_alternation_ascii_000` | `86d13ce5bc39d075` | Open |
| 579 | 4.56× | 101,091 | 22,160 | `unicode_prose` | `(?s)not found:\|could not determine executable` | `go_alternation_ascii_000` | `207119c4e9a03ce0` | Open |
| 580 | 4.53× | 4,017 | 886 | `pattern_text` | `(pi\|e)\s*(pi\|e)` | `dotnet_alternation_unicode_000` | `cda9eda0ca351f58` | Open |
| 581 | 4.53× | 1,008,626 | 222,526 | `alternating` | `\d.\d.\d` | `go_class_unicode_000` | `159699df8dc05d55` | Open |
| 582 | 4.51× | 289,010 | 64,124 | `literal_dense` | `(?:\\\|\/\|^)(?:extras\|extrafanart\|behind the scenes\|deleted scenes\|featurettes\|interviews\|other\|scenes\|sample[s]?\|shorts\|trailers)(?:\\\|\/)` | `dotnet_alternation_ascii_anchored_000` | `a129b6110aea1cce` | Open |
| 583 | 4.50× | 289,021 | 64,162 | `literal_dense` | `(?:\\\|\/\|^)(?:extras\|extrafanart\|behind the scenes\|deleted scenes\|featurettes\|interviews\|other\|scenes\|samples\|shorts\|trailers\|theme[-_. ]music\|backdrops)(?:\\\|\` … | `dotnet_alternation_ascii_anchored_001` | `0fd11831d2d1d448` | Open |
| 584 | 4.49× | 999,785 | 222,516 | `alternating` | `^.*?\/\s*` | `dotnet_repeat_unicode_anchored_001` | `86703ca61ff36b48` | Open |
| 585 | 4.46× | 303,073 | 68,009 | `zero_run` | `  CHARSET \w+$ ` | `dotnet_repeat_unicode_anchored_005` | `04a8a002f9fd1c5d` | Open |
| 586 | 4.46× | 3,917 | 879 | `a_run_256` | `(?i)^class$\|transition` | `go_alternation_unicode_anchored_004` | `9b397c799e57c44b` | Open |
| 587 | 4.44× | 1,565,609 | 352,568 | `zero_run` | `[a-zA-Z]+\|[0-9]+` | `go_alternation_ascii_000` | `bf7592e45893108f` | Open |
| 588 | 4.44× | 301,886 | 68,034 | `literal_dense` | `(nonce-\|nonce=")[A-Za-z0-9+/=_-]+` | `go_alternation_ascii_000` | `2eccabe921e69e1a` | Open |
| 589 | 4.42× | 1,606 | 363 | `a_run_256` | `` ['`´] `` | `go_class_unicode_001` | `d2bdfb8c821aadfa` | Open |
| 590 | 4.42× | 6,121,726 | 1,386,532 | `ascii_prose` | `[A-Za-z_][A-Za-z0-9_]*(?:\.[A-Za-z_][A-Za-z0-9_]*)*` | `go_nested_repeat_ascii_000` | `1903e1dfed7ec64b` | Open |
| 591 | 4.41× | 2,485 | 563 | `pattern_text` | `(?:\s\|^\|\(\|\[)([0-9a-zA-Z-_\.]+)/([0-9a-zA-Z-_\.]+)@([0-9a-f]{7,64})(?:\s\|$\|\)\|\]\|[:;,.?!]\s\|[:;,.?!]$)` | `go_alternation_unicode_anchored_004` | `a2cf218666a26670` | Open |
| 592 | 4.40× | 3,459 | 786 | `pattern_text` | `\beyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\b` | `dotnet_repeat_ascii_anchored_001` | `c768ae6be6b81f90` | Open |
| 593 | 4.35× | 14,234 | 3,269 | `alternating` | `\b(H\.?264)\b` | `dotnet_repeat_ascii_anchored_001` | `cc2f9817cd6f4f1f` | Open |
| 594 | 4.35× | 14,234 | 3,269 | `alternating` | `\b(H\.?265)\b` | `dotnet_repeat_ascii_anchored_001` | `5908a220184b8dde` | Open |
| 595 | 4.29× | 649,736 | 151,608 | `unicode_prose` | `(?m)^(\s*--.*\|\s*)$` | `go_alternation_unicode_anchored_002` | `612c3770aa230a87` | Open |
| 596 | 4.28× | 3,074,101 | 718,641 | `unicode_prose` | `[a-zA-Z0-9-_]+={0,2}` | `dotnet_repeat_ascii_000` | `6a9b71f40d0952a5` | Open |
| 597 | 4.25× | 946,522 | 222,530 | `alternating` | `` ^[^`].*?[`]+.*?[^`]$\|^[`].*[`]+.*[`]$\|^[`]+.*[^`]$\|^[^`].*[`]+$ `` | `go_alternation_unicode_anchored_002` | `982abe3ced31a469` | Open |
| 598 | 4.25× | 946,521 | 222,637 | `alternating` | `^(?<scheme>.*://)?(?<host>[^:]*)(?<port>:[0-9]{1,5})?$` | `dotnet_nested_repeat_unicode_anchored_001` | `86ee4509da39a24f` | Open |
| 599 | 4.24× | 2,080 | 490 | `pattern_text` | `\(\s*\/\s*` | `dotnet_repeat_unicode_005` | `7a36e5770bf54854` | Open |
| 600 | 4.24× | 71,232 | 16,783 | `unicode_prose` | `\b(?:Legendado\|Leg\|Dublado\|Dub\|[AÁ]udio)\b` | `dotnet_alternation_unicode_anchored_001` | `e5d41db3cafdd14a` | Open |
| 601 | 4.24× | 641,037 | 151,102 | `unicode_prose` | `Commit Hash: (<developer build>)\|([0-9a-fA-F]{40})` | `dotnet_alternation_ascii_000` | `e9a85a6250d8c3de` | Open |
| 602 | 4.24× | 14,534 | 3,427 | `literal_sparse` | `KitsRoot\d*` | `dotnet_repeat_unicode_005` | `62122866adfa1232` | Open |
| 603 | 4.24× | 2,293,752 | 541,072 | `a_run_65536` | `@?using ([^;]+);?$` | `dotnet_repeat_unicode_anchored_004` | `aaa27db6895e05d9` | Open |
| 604 | 4.24× | 2,293,723 | 541,097 | `a_run_65536` | `(?:^\|/)data/([^/]{2,})$` | `go_alternation_unicode_anchored_003` | `1599ae7df80a505d` | Open |
| 605 | 4.24× | 1,610 | 380 | `a_run_256` | `\b(?:CUI\|CIF)\s*[:#]?\s*(?:RO)?\d{2,10}\b` | `go_alternation_unicode_anchored_003` | `d8f19cbbd7f51497` | Open |
| 606 | 4.24× | 1,003,512 | 236,944 | `alternating` | `@?using ([^;]+);?$` | `dotnet_repeat_unicode_anchored_004` | `aaa27db6895e05d9` | Open |
| 607 | 4.23× | 1,003,483 | 236,969 | `alternating` | `(?:^\|/)data/([^/]{2,})$` | `go_alternation_unicode_anchored_003` | `1599ae7df80a505d` | Open |
| 608 | 4.23× | 288,001 | 68,042 | `literal_dense` | `Commands.Common` | `dotnet_class_unicode_000` | `082bd6885398effe` | Open |
| 609 | 4.23× | 671,992 | 158,800 | `ascii_prose` | `@?using ([^;]+);?$` | `dotnet_repeat_unicode_anchored_004` | `aaa27db6895e05d9` | Open |
| 610 | 4.22× | 24,333 | 5,760 | `pattern_text` | `(([0-9a-fA-F]{1,4}:){7,7}[0-9a-fA-F]{1,4}\|([0-9a-fA-F]{1,4}:){1,7}:\|([0-9a-fA-F]{1,4}:){1,6}:[0-9a-fA-F]{1,4}\|([0-9a-fA-F]{1,4}:){1,5}(:[0-9a-fA-F]{1,4}){1,2}\|(` … | `go_nested_repeat_ascii_000` | `017e5fd26e49d14b` | Open |
| 611 | 4.22× | 92,809 | 21,972 | `ascii_prose` | `(?i)\byesterday(?:[\s,]+(?:at){0,1}\s*\|[\s,]*\|$)` | `dotnet_alternation_unicode_anchored_001` | `43cf82c3d90a1968` | Open |
| 612 | 4.22× | 286,887 | 67,996 | `literal_sparse` | `@?using ([^;]+);?$` | `dotnet_repeat_unicode_anchored_004` | `aaa27db6895e05d9` | Open |
| 613 | 4.22× | 286,642 | 67,948 | `literal_dense` | `@?using ([^;]+);?$` | `dotnet_repeat_unicode_anchored_004` | `aaa27db6895e05d9` | Open |
| 614 | 4.22× | 286,712 | 67,984 | `newline_run` | `@?using ([^;]+);?$` | `dotnet_repeat_unicode_anchored_004` | `aaa27db6895e05d9` | Open |
| 615 | 4.22× | 286,712 | 67,984 | `space_run` | `@?using ([^;]+);?$` | `dotnet_repeat_unicode_anchored_004` | `aaa27db6895e05d9` | Open |
| 616 | 4.22× | 286,712 | 67,984 | `zero_run` | `@?using ([^;]+);?$` | `dotnet_repeat_unicode_anchored_004` | `aaa27db6895e05d9` | Open |
| 617 | 4.22× | 938,400 | 222,564 | `alternating` | `^.*\-(.*)$` | `dotnet_repeat_unicode_anchored_001` | `039713f7da5b3fa3` | Open |
| 618 | 4.22× | 286,823 | 68,042 | `literal_sparse` | `(?:^\|/)data/([^/]{2,})$` | `go_alternation_unicode_anchored_003` | `1599ae7df80a505d` | Open |
| 619 | 4.22× | 286,683 | 68,009 | `literal_dense` | `(?:^\|/)data/([^/]{2,})$` | `go_alternation_unicode_anchored_003` | `1599ae7df80a505d` | Open |
| 620 | 4.22× | 286,683 | 68,009 | `newline_run` | `(?:^\|/)data/([^/]{2,})$` | `go_alternation_unicode_anchored_003` | `1599ae7df80a505d` | Open |
| 621 | 4.22× | 286,683 | 68,009 | `space_run` | `(?:^\|/)data/([^/]{2,})$` | `go_alternation_unicode_anchored_003` | `1599ae7df80a505d` | Open |
| 622 | 4.22× | 286,683 | 68,009 | `zero_run` | `(?:^\|/)data/([^/]{2,})$` | `go_alternation_unicode_anchored_003` | `1599ae7df80a505d` | Open |
| 623 | 4.20× | 934,364 | 222,528 | `alternating` | `^(?<title>.+?)(?:\W\|_.)?[\(\[]?(?<year>\d{4})[\]\)]?` | `dotnet_alternation_unicode_anchored_000` | `586f14af93a01bec` | Open |
| 624 | 4.19× | 143,352 | 34,192 | `a_run_4096` | `@?using ([^;]+);?$` | `dotnet_repeat_unicode_anchored_004` | `aaa27db6895e05d9` | Open |
| 625 | 4.19× | 143,323 | 34,217 | `a_run_4096` | `(?:^\|/)data/([^/]{2,})$` | `go_alternation_unicode_anchored_003` | `1599ae7df80a505d` | Open |
| 626 | 4.19× | 632,663 | 151,102 | `unicode_prose` | `golang\.org/x/\|github\.com/syncthing\|^[^.]+(/\|$)` | `go_alternation_unicode_anchored_004` | `9e767f3159a168c2` | Open |
| 627 | 4.18× | 65,650 | 15,709 | `a_run_65536` | `[\/\\]+` | `dotnet_repeat_ascii_000` | `8b48732dd3b5ae5f` | Open |
| 628 | 4.18× | 1,833 | 439 | `a_run_256` | `Сезон\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `f7fc10b89ab93083` | Open |
| 629 | 4.18× | 1,833 | 439 | `a_run_256` | `ТВ[-]*(?:(\d+))` | `dotnet_repeat_unicode_006` | `4627e38ada83eb38` | Open |
| 630 | 4.18× | 1,833 | 439 | `a_run_256` | `Сезон\s*[:]*\s+(\d+)` | `dotnet_repeat_unicode_006` | `b1184da3085af016` | Open |
| 631 | 4.17× | 1,831 | 439 | `a_run_256` | `Сезон\s*[:]*\s+(\d+).+(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)\s*з\s*([\w?])` | `dotnet_nested_repeat_unicode_001` | `24e4f6a0f7697b32` | Open |
| 632 | 4.17× | 1,831 | 439 | `a_run_256` | `Сезон\s*[:]*\s+(\d+).+(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `489890a0b021431d` | Open |
| 633 | 4.17× | 1,831 | 439 | `a_run_256` | `Сезон\s*[:]*\s+(\d+).+(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)\s*из\s*([\w?])` | `dotnet_nested_repeat_unicode_001` | `8c8d576c1ff30fe7` | Open |
| 634 | 4.17× | 1,831 | 439 | `a_run_256` | `Сезон\s*[:]*\s+(\d+).+(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `e17fc4d34930efa6` | Open |
| 635 | 4.16× | 668,947 | 160,912 | `unicode_prose` | `@?using ([^;]+);?$` | `dotnet_repeat_unicode_anchored_004` | `aaa27db6895e05d9` | Open |
| 636 | 4.16× | 9,698 | 2,333 | `unicode_prose` | `\b(H\.?264)\b` | `dotnet_repeat_ascii_anchored_001` | `cc2f9817cd6f4f1f` | Open |
| 637 | 4.16× | 9,698 | 2,333 | `unicode_prose` | `\b(H\.?265)\b` | `dotnet_repeat_ascii_anchored_001` | `5908a220184b8dde` | Open |
| 638 | 4.16× | 668,909 | 160,937 | `unicode_prose` | `(?:^\|/)data/([^/]{2,})$` | `go_alternation_unicode_anchored_003` | `1599ae7df80a505d` | Open |
| 639 | 4.15× | 1,379 | 332 | `a_run_4096` | `/documents/(?<documentIndex>\d*)/sentences/(?<sentenceIndex>\d*)/assessments/(?<assessmentIndex>\d*)$` | `dotnet_repeat_unicode_anchored_004` | `226f24c28167a5c0` | Open |
| 640 | 4.14× | 9,572 | 2,313 | `ascii_prose` | `\b(H\.?264)\b` | `dotnet_repeat_ascii_anchored_001` | `cc2f9817cd6f4f1f` | Open |
| 641 | 4.14× | 9,572 | 2,313 | `ascii_prose` | `\b(H\.?265)\b` | `dotnet_repeat_ascii_anchored_001` | `5908a220184b8dde` | Open |
| 642 | 4.12× | 10,465 | 2,537 | `a_run_256` | `  CHARSET \w+$ ` | `dotnet_repeat_unicode_anchored_005` | `04a8a002f9fd1c5d` | Open |
| 643 | 4.12× | 917,787 | 222,514 | `alternating` | `(,?[_ ]+(?:or\|and)[_ ]+)\|(,[ ]*)` | `go_alternation_ascii_000` | `2371a65b07d3ebbe` | Open |
| 644 | 4.12× | 2,228,172 | 541,097 | `a_run_65536` | `Category: (.+)$` | `dotnet_repeat_unicode_anchored_004` | `33d84d2133793e3f` | Open |
| 645 | 4.11× | 621,562 | 151,090 | `unicode_prose` | `(?i)([ex]([0-9]{2})(?:[^0-9]\|$))` | `go_alternation_unicode_anchored_000` | `46ffbbab00787e41` | Open |
| 646 | 4.11× | 974,796 | 236,969 | `alternating` | `Category: (.+)$` | `dotnet_repeat_unicode_anchored_004` | `33d84d2133793e3f` | Open |
| 647 | 4.11× | 6,261 | 1,524 | `a_run_4096` | `\+{2,}` | `dotnet_repeat_ascii_000` | `bd22182381786f56` | Open |
| 648 | 4.10× | 68,322 | 16,683 | `unicode_prose` | `[​‌‍﻿]` | `go_class_unicode_001` | `c512a7a079dc7ce8` | Open |
| 649 | 4.09× | 278,748 | 68,075 | `literal_sparse` | `Category: (.+)$` | `dotnet_repeat_unicode_anchored_004` | `33d84d2133793e3f` | Open |
| 650 | 4.09× | 278,476 | 68,009 | `literal_dense` | `Category: (.+)$` | `dotnet_repeat_unicode_anchored_004` | `33d84d2133793e3f` | Open |
| 651 | 4.09× | 278,476 | 68,009 | `space_run` | `Category: (.+)$` | `dotnet_repeat_unicode_anchored_004` | `33d84d2133793e3f` | Open |
| 652 | 4.09× | 278,476 | 68,009 | `zero_run` | `Category: (.+)$` | `dotnet_repeat_unicode_anchored_004` | `33d84d2133793e3f` | Open |
| 653 | 4.09× | 3,171 | 775 | `pattern_text` | `(?m)^// (Code\|This file is) [Gg]enerated.*DO NOT EDIT` | `go_alternation_unicode_anchored_002` | `a13fb01157bd86c4` | Open |
| 654 | 4.09× | 2,197 | 537 | `pattern_text` | `(?:\s\|^\|\(\|\[)([0-9a-zA-Z-_\.]+/[0-9a-zA-Z-_\.]+[#!][0-9]+)(?:\s\|$\|\)\|\]\|[:;,.?!]\s\|[:;,.?!]$)` | `go_alternation_unicode_anchored_003` | `3734f78d177acafc` | Open |
| 655 | 4.09× | 2,782 | 680 | `pattern_text` | `(?<episode>\{episode(?:\:0+)?})` | `dotnet_nested_repeat_ascii_000` | `ec780915e38f6647` | Open |
| 656 | 4.09× | 609,987 | 149,118 | `ascii_prose` | `(?i)(?:^\|\s)MAXVALUE\s+(-?\d+)` | `go_alternation_unicode_anchored_003` | `c09b41d260789b3e` | Open |
| 657 | 4.09× | 909,808 | 222,526 | `alternating` | `(\w+\s\S+)` | `dotnet_repeat_unicode_000` | `7707bfcf58cbe02b` | Open |
| 658 | 4.09× | 4,586 | 1,122 | `pattern_text` | `[\[\(]\s*[\)\]]` | `dotnet_repeat_unicode_001` | `c6efd9e7d2c702df` | Open |
| 659 | 4.07× | 28,786 | 7,069 | `alternating` | `[\/\\]+` | `dotnet_repeat_ascii_000` | `8b48732dd3b5ae5f` | Open |
| 660 | 4.07× | 139,212 | 34,217 | `a_run_4096` | `Category: (.+)$` | `dotnet_repeat_unicode_anchored_004` | `33d84d2133793e3f` | Open |
| 661 | 4.04× | 257,947 | 63,826 | `literal_dense` | `Commit Hash: (<developer build>)\|([0-9a-fA-F]{40})` | `dotnet_alternation_ascii_000` | `e9a85a6250d8c3de` | Open |
| 662 | 4.04× | 601,768 | 149,118 | `ascii_prose` | `(?i)(?:^\|\s)MINVALUE\s+(-?\d+)` | `go_alternation_unicode_anchored_003` | `5eb3ad6697009b00` | Open |
| 663 | 4.01× | 597,766 | 149,162 | `ascii_prose` | `(^\s+\|\s+$)` | `dotnet_alternation_unicode_anchored_000` | `39c6fa160be222da` | Open |
| 664 | 4.00× | 2,162,685 | 541,072 | `a_run_65536` | `(?:/\|t\.)rss\?.+$` | `dotnet_alternation_unicode_anchored_001` | `c734b44848bff3ce` | Open |
| 665 | 3.99× | 946,173 | 236,944 | `alternating` | `(?:/\|t\.)rss\?.+$` | `dotnet_alternation_unicode_anchored_001` | `c734b44848bff3ce` | Open |
| 666 | 3.99× | 19,570 | 4,909 | `unicode_prose` | `[\/\\]+` | `dotnet_repeat_ascii_000` | `8b48732dd3b5ae5f` | Open |
| 667 | 3.98× | 270,267 | 67,948 | `literal_dense` | `(?:/\|t\.)rss\?.+$` | `dotnet_alternation_unicode_anchored_001` | `c734b44848bff3ce` | Open |
| 668 | 3.98× | 270,432 | 67,999 | `literal_sparse` | `(?:/\|t\.)rss\?.+$` | `dotnet_alternation_unicode_anchored_001` | `c734b44848bff3ce` | Open |
| 669 | 3.98× | 270,333 | 67,984 | `space_run` | `(?:/\|t\.)rss\?.+$` | `dotnet_alternation_unicode_anchored_001` | `c734b44848bff3ce` | Open |
| 670 | 3.98× | 270,333 | 67,984 | `zero_run` | `(?:/\|t\.)rss\?.+$` | `dotnet_alternation_unicode_anchored_001` | `c734b44848bff3ce` | Open |
| 671 | 3.97× | 25,270 | 6,359 | `ascii_prose` | `dbConn\.(Exec\|InsertGame\|Query\|QueryRow)\(` | `go_alternation_ascii_000` | `29b4bb7992d53470` | Open |
| 672 | 3.97× | 548 | 138 | `empty` | `\&xl=(?<size>\d+)` | `dotnet_repeat_unicode_002` | `0f73a5fbee7e3fb2` | Open |
| 673 | 3.97× | 25,272 | 6,368 | `ascii_prose` | `-thumb\.(?:png\|jpg)` | `dotnet_alternation_ascii_000` | `05f1e2c1f3186b1c` | Open |
| 674 | 3.97× | 25,272 | 6,368 | `ascii_prose` | `\.Must(?:Put\|Delete)\(` | `go_alternation_ascii_000` | `811bdb274d416632` | Open |
| 675 | 3.97× | 591,695 | 149,118 | `ascii_prose` | `(?i)(^\|[^[:alnum:]_-])(drive\|submit)([^[:alnum:]_-]\|$)` | `go_alternation_unicode_anchored_000` | `14e2b0baa76cd9a3` | Open |
| 676 | 3.96× | 88,135 | 22,260 | `unicode_prose` | `\b(part\|special\|edition\|christmas)\b\s?` | `dotnet_alternation_unicode_anchored_001` | `521af9eb8b408b10` | Open |
| 677 | 3.96× | 546 | 138 | `empty` | `<script\s+type="importmap"\s*>\s*</script>` | `dotnet_repeat_unicode_005` | `4dbfb6718a60010e` | Open |
| 678 | 3.95× | 4,724 | 1,195 | `literal_dense` | `\b(H\.?264)\b` | `dotnet_repeat_ascii_anchored_001` | `cc2f9817cd6f4f1f` | Open |
| 679 | 3.95× | 4,724 | 1,195 | `literal_dense` | `\b(H\.?265)\b` | `dotnet_repeat_ascii_anchored_001` | `5908a220184b8dde` | Open |
| 680 | 3.95× | 135,165 | 34,192 | `a_run_4096` | `(?:/\|t\.)rss\?.+$` | `dotnet_alternation_unicode_anchored_001` | `c734b44848bff3ce` | Open |
| 681 | 3.93× | 25,309 | 6,439 | `unicode_prose` | `dbConn\.(Exec\|InsertGame\|Query\|QueryRow)\(` | `go_alternation_ascii_000` | `29b4bb7992d53470` | Open |
| 682 | 3.93× | 25,311 | 6,448 | `unicode_prose` | `-thumb\.(?:png\|jpg)` | `dotnet_alternation_ascii_000` | `05f1e2c1f3186b1c` | Open |
| 683 | 3.92× | 25,300 | 6,448 | `unicode_prose` | `\.Must(?:Put\|Delete)\(` | `go_alternation_ascii_000` | `811bdb274d416632` | Open |
| 684 | 3.91× | 586,514 | 149,908 | `ascii_prose` | `(^\|\s)(s\d{2})(\s\|$)` | `dotnet_alternation_unicode_anchored_000` | `970807dc6b46c155` | Open |
| 685 | 3.90× | 582,236 | 149,118 | `ascii_prose` | `(\([\p{IsCyrillic}\W]+\))\|(^[\p{IsCyrillic}\W\d]+\/ )\|([\p{IsCyrillic} \-]+,+)\|([\p{IsCyrillic}]+)` | `dotnet_alternation_unicode_anchored_001` | `1a2f5cbdcc293443` | Open |
| 686 | 3.89× | 421,139 | 108,171 | `unicode_prose` | `\b(go (test\|build\|vet\|run\|mod\|get\|install\|generate\|work\|clean)\|brew (install\|upgrade\|uninstall\|reinstall\|tap)\|golangci-lint\|gofmt\|pytest\|python3? -m\|uv (run\|pip` … | `go_alternation_ascii_anchored_001` | `9d2b9d5fe029d5e2` | Open |
| 687 | 3.89× | 582,474 | 149,624 | `ascii_prose` | `(?m)^(\s*--.*\|\s*)$` | `go_alternation_unicode_anchored_002` | `612c3770aa230a87` | Open |
| 688 | 3.87× | 247,944 | 64,089 | `literal_dense` | `\b(espa[ñn]ol\|spanish\|castellano\|spa)\b` | `dotnet_alternation_unicode_anchored_001` | `e40bff71591b2dc0` | Open |
| 689 | 3.86× | 575,535 | 149,118 | `ascii_prose` | `(?:\s\|^\|\(\|\[)([0-9a-f]{7,64})(?:\s\|$\|\)\|\]\|[.,:](\s\|$))` | `go_alternation_unicode_anchored_004` | `cef95c28538a9834` | Open |
| 690 | 3.85× | 1,727 | 448 | `a_run_256` | `torrents\.php\?id=([0-9]+)` | `dotnet_repeat_ascii_000` | `d78f03e70ebd1ad7` | Open |
| 691 | 3.84× | 2,668 | 695 | `pattern_text` | ` \[GNUPG:] (GOODSIG\|BADSIG\|EXPSIG\|EXPKEYSIG\|REVKEYSIG\|ERRSIG) ([0-9A-F]+)  ` | `go_alternation_ascii_000` | `f56784a1a23a8e6f` | Open |
| 692 | 3.82× | 2,564 | 671 | `pattern_text` | `(?<season>\{season(?:\:0+)?})` | `dotnet_nested_repeat_ascii_000` | `ff9c08a4888e664f` | Open |
| 693 | 3.82× | 569,308 | 149,174 | `ascii_prose` | `^\{\.?([^{}]+)\}$\|^\.?([^{}]+)$` | `go_alternation_unicode_anchored_002` | `add9a269b274b9a3` | Open |
| 694 | 3.81× | 2,758 | 723 | `pattern_text` | `^(?<title>.+?)(?:\W\|_.)?[\(\[]?(?<year>\d{4})[\]\)]?` | `dotnet_alternation_unicode_anchored_000` | `586f14af93a01bec` | Open |
| 695 | 3.81× | 848,347 | 222,526 | `alternating` | `Commit Hash: (<developer build>)\|([0-9a-fA-F]{40})` | `dotnet_alternation_ascii_000` | `e9a85a6250d8c3de` | Open |
| 696 | 3.81× | 5,896,940 | 1,548,068 | `ascii_prose` | `[0-9a-zA-Z]+\|\%\|\+\|\-` | `go_alternation_ascii_000` | `aba0d3a0f7950faf` | Open |
| 697 | 3.80× | 8,660 | 2,279 | `literal_dense` | `[\/\\]+` | `dotnet_repeat_ascii_000` | `8b48732dd3b5ae5f` | Open |
| 698 | 3.78× | 564,122 | 149,118 | `ascii_prose` | `golang\.org/x/\|github\.com/syncthing\|^[^.]+(/\|$)` | `go_alternation_unicode_anchored_004` | `9e767f3159a168c2` | Open |
| 699 | 3.77× | 23,994 | 6,359 | `ascii_prose` | `log\.Printf\("(SetPending\|DeletePending\|AddImportedRef\|AddHeldKey)` | `go_alternation_ascii_000` | `ed7c4c2721c347cf` | Open |
| 700 | 3.77× | 1,708 | 453 | `pattern_text` | `(?i)\b((rus\.eng\|ita\.eng))\b` | `go_alternation_unicode_anchored_002` | `ba93102837455df6` | Open |
| 701 | 3.75× | 2,031,654 | 541,097 | `a_run_65536` | `(-(trailer\|other\|behindthescenes\|deleted\|featurette\|interview\|scene\|short)\.[^.]+$)` | `dotnet_alternation_unicode_anchored_000` | `774cfe3ded87b4d9` | Open |
| 702 | 3.75× | 888,870 | 236,969 | `alternating` | `(-(trailer\|other\|behindthescenes\|deleted\|featurette\|interview\|scene\|short)\.[^.]+$)` | `dotnet_alternation_unicode_anchored_000` | `774cfe3ded87b4d9` | Open |
| 703 | 3.74× | 253,928 | 67,945 | `literal_dense` | `(-(trailer\|other\|behindthescenes\|deleted\|featurette\|interview\|scene\|short)\.[^.]+$)` | `dotnet_alternation_unicode_anchored_000` | `774cfe3ded87b4d9` | Open |
| 704 | 3.74× | 254,455 | 68,109 | `literal_sparse` | `(-(trailer\|other\|behindthescenes\|deleted\|featurette\|interview\|scene\|short)\.[^.]+$)` | `dotnet_alternation_unicode_anchored_000` | `774cfe3ded87b4d9` | Open |
| 705 | 3.73× | 253,990 | 68,009 | `newline_run` | `(-(trailer\|other\|behindthescenes\|deleted\|featurette\|interview\|scene\|short)\.[^.]+$)` | `dotnet_alternation_unicode_anchored_000` | `774cfe3ded87b4d9` | Open |
| 706 | 3.73× | 253,990 | 68,009 | `space_run` | `(-(trailer\|other\|behindthescenes\|deleted\|featurette\|interview\|scene\|short)\.[^.]+$)` | `dotnet_alternation_unicode_anchored_000` | `774cfe3ded87b4d9` | Open |
| 707 | 3.73× | 253,990 | 68,009 | `zero_run` | `(-(trailer\|other\|behindthescenes\|deleted\|featurette\|interview\|scene\|short)\.[^.]+$)` | `dotnet_alternation_unicode_anchored_000` | `774cfe3ded87b4d9` | Open |
| 708 | 3.73× | 62,168 | 16,648 | `ascii_prose` | `-(ci\|dev)` | `dotnet_alternation_ascii_000` | `8022e08fc48b1a16` | Open |
| 709 | 3.73× | 24,027 | 6,439 | `unicode_prose` | `log\.Printf\("(SetPending\|DeletePending\|AddImportedRef\|AddHeldKey)` | `go_alternation_ascii_000` | `ed7c4c2721c347cf` | Open |
| 710 | 3.73× | 42,298,737 | 11,337,987 | `unicode_prose` | `(?i)(?:^\|[^\w:.])(\d+[ \t]+(?:failed\|failures?\|errors?\|warnings?\|problems?))\b` | `go_alternation_unicode_anchored_003` | `f1361f988f22f0c0` | Open |
| 711 | 3.73× | 555,490 | 149,106 | `ascii_prose` | `([a-z]+)([A-Z])` | `dotnet_repeat_ascii_000` | `1494b6db462883e8` | Open |
| 712 | 3.71× | 3,217 | 866 | `ascii_prose` | `^.*?\/\s*` | `dotnet_repeat_unicode_anchored_001` | `86703ca61ff36b48` | Open |
| 713 | 3.71× | 127,014 | 34,217 | `a_run_4096` | `(-(trailer\|other\|behindthescenes\|deleted\|featurette\|interview\|scene\|short)\.[^.]+$)` | `dotnet_alternation_unicode_anchored_000` | `774cfe3ded87b4d9` | Open |
| 714 | 3.68× | 1,278,685 | 347,069 | `ascii_prose` | `(?:\\\|\/\|^)(?:@eadir\|\.@__thumb\|plex versions\|\.[^\\/]+)(?:\\\|\/)` | `dotnet_alternation_unicode_anchored_001` | `80ee8cbda80fbd2e` | Open |
| 715 | 3.68× | 2,266,387 | 615,473 | `unicode_prose` | `[A-Za-z_][A-Za-z0-9_]*(?:\.[A-Za-z_][A-Za-z0-9_]*)*` | `go_nested_repeat_ascii_000` | `1903e1dfed7ec64b` | Open |
| 716 | 3.68× | 548,200 | 149,106 | `ascii_prose` | `(?i)([ex]([0-9]{2})(?:[^0-9]\|$))` | `go_alternation_unicode_anchored_000` | `46ffbbab00787e41` | Open |
| 717 | 3.67× | 8,373 | 2,279 | `literal_sparse` | `[\/\\]+` | `dotnet_repeat_ascii_000` | `8b48732dd3b5ae5f` | Open |
| 718 | 3.66× | 8,306 | 2,269 | `space_run` | `[\/\\]+` | `dotnet_repeat_ascii_000` | `8b48732dd3b5ae5f` | Open |
| 719 | 3.65× | 543,823 | 149,118 | `ascii_prose` | `(?:^\|[-._ ])(p027\|p0801\|\d{2,3}E-?\d{2}S)[-._ ]` | `dotnet_alternation_unicode_anchored_001` | `2eaf3352b5487dbf` | Open |
| 720 | 3.64× | 8,306 | 2,279 | `newline_run` | `[\/\\]+` | `dotnet_repeat_ascii_000` | `8b48732dd3b5ae5f` | Open |
| 721 | 3.64× | 8,306 | 2,279 | `zero_run` | `[\/\\]+` | `dotnet_repeat_ascii_000` | `8b48732dd3b5ae5f` | Open |
| 722 | 3.64× | 542,860 | 149,118 | `ascii_prose` | `Commit Hash: (<developer build>)\|([0-9a-fA-F]{40})` | `dotnet_alternation_ascii_000` | `e9a85a6250d8c3de` | Open |
| 723 | 3.62× | 44,812 | 12,372 | `ascii_prose` | `(\r?\n){2,}` | `dotnet_nested_repeat_ascii_000` | `22a95993a9b4d94d` | Open |
| 724 | 3.61× | 2,764 | 766 | `pattern_text` | `\b(?:CUI\|CIF)\s*[:#]?\s*(?:RO)?\d{2,10}\b` | `go_alternation_unicode_anchored_003` | `d8f19cbbd7f51497` | Open |
| 725 | 3.60× | 12,050 | 3,344 | `literal_sparse` | `\bPart\s+\d+\b` | `dotnet_repeat_unicode_anchored_004` | `435cd555094c9bf3` | Open |
| 726 | 3.57× | 8,117 | 2,271 | `pattern_text` | `\s*(?:[<>?*\|])` | `dotnet_repeat_unicode_001` | `7972a67b0a86de1f` | Open |
| 727 | 3.57× | 2,356 | 660 | `a_run_256` | `(image/*\|audio/*\|video/*\|application/octet-stream\|multipart/form-data)` | `dotnet_alternation_ascii_000` | `99751256eaf34942` | Open |
| 728 | 3.56× | 8,952 | 2,512 | `a_run_256` | `@?using ([^;]+);?$` | `dotnet_repeat_unicode_anchored_004` | `aaa27db6895e05d9` | Open |
| 729 | 3.56× | 491 | 138 | `empty` | `Microsoft Visual Studio Solution File, Format Version (\d?\d.\d\d)` | `dotnet_repeat_unicode_002` | `5293d1378c4ecf57` | Open |
| 730 | 3.55× | 379,140 | 106,874 | `ascii_prose` | `(?i)(password\|passwd\|pwd\|secret\|token\|api_key\|apikey\|access_token\|client_secret\|auth_token\|private_key)=[^&\s]+` | `go_alternation_unicode_000` | `95add066dde89123` | Open |
| 731 | 3.55× | 3,493 | 985 | `pattern_text` | `(?s)(<D:(response\|lockroot)>)<D:href>/?([^<]*)/?</D:href>` | `go_alternation_unicode_000` | `8b99093739f32e88` | Open |
| 732 | 3.54× | 58,685 | 16,576 | `ascii_prose` | `(?i)\bago` | `dotnet_class_ascii_anchored_000` | `84c118753ce6608d` | Open |
| 733 | 3.54× | 488 | 138 | `empty` | `name="(?<name>[^"]+)"` | `dotnet_repeat_unicode_003` | `0e4ebaa0d8cb8243` | Open |
| 734 | 3.53× | 533,054 | 151,102 | `unicode_prose` | `(?im)\s+(where\|group\s+by\|having\|order\|limit\|with)\s+?` | `go_alternation_unicode_000` | `3de74207e45bbd8a` | Open |
| 735 | 3.52× | 8,923 | 2,537 | `a_run_256` | `(?:^\|/)data/([^/]{2,})$` | `go_alternation_unicode_anchored_003` | `1599ae7df80a505d` | Open |
| 736 | 3.49× | 4,154 | 1,189 | `space_run` | `\b(H\.?264)\b` | `dotnet_repeat_ascii_anchored_001` | `cc2f9817cd6f4f1f` | Open |
| 737 | 3.49× | 4,154 | 1,189 | `space_run` | `\b(H\.?265)\b` | `dotnet_repeat_ascii_anchored_001` | `5908a220184b8dde` | Open |
| 738 | 3.49× | 4,172 | 1,195 | `literal_sparse` | `\b(H\.?264)\b` | `dotnet_repeat_ascii_anchored_001` | `cc2f9817cd6f4f1f` | Open |
| 739 | 3.49× | 4,172 | 1,195 | `literal_sparse` | `\b(H\.?265)\b` | `dotnet_repeat_ascii_anchored_001` | `5908a220184b8dde` | Open |
| 740 | 3.49× | 13,403 | 3,841 | `pattern_text` | `\w*at (?<Method>.+) *(\[0x(?<IL>.+)\]\|<0x.+ \+ 0x(?<NativeOffset>.+)>( (?<MethodIndex>\d+)\|)) in <(?<MVID>[^>#]+)(#(?<AOTID>[^>]+)\|)>:0` | `dotnet_alternation_unicode_000` | `2071d3441fa02751` | Open |
| 741 | 3.49× | 596,937 | 171,283 | `ascii_prose` | `[0-9]{2}[0-9]+[ip]` | `dotnet_repeat_ascii_000` | `e8b8b31d4f3e7563` | Open |
| 742 | 3.48× | 20,532 | 5,906 | `pattern_text` | `(?is)(?:\btrue\b\|\bfalse\b)[\s)]*(?:=\|!=\|<>)\|(?:=\|!=\|<>)[\s(]*(?:\btrue\b\|\bfalse\b)` | `go_alternation_unicode_anchored_004` | `e3de0b2bad6c4270` | Open |
| 743 | 3.48× | 4,154 | 1,195 | `newline_run` | `\b(H\.?264)\b` | `dotnet_repeat_ascii_anchored_001` | `cc2f9817cd6f4f1f` | Open |
| 744 | 3.48× | 4,154 | 1,195 | `zero_run` | `\b(H\.?264)\b` | `dotnet_repeat_ascii_anchored_001` | `cc2f9817cd6f4f1f` | Open |
| 745 | 3.48× | 4,154 | 1,195 | `newline_run` | `\b(H\.?265)\b` | `dotnet_repeat_ascii_anchored_001` | `5908a220184b8dde` | Open |
| 746 | 3.48× | 4,154 | 1,195 | `zero_run` | `\b(H\.?265)\b` | `dotnet_repeat_ascii_anchored_001` | `5908a220184b8dde` | Open |
| 747 | 3.45× | 1,145 | 332 | `pattern_text` | `WindowsAzure.Commands.Sync.dll$` | `dotnet_class_unicode_anchored_000` | `d33216ed876a491e` | Open |
| 748 | 3.44× | 512,806 | 149,118 | `ascii_prose` | `(?i)([A-Z]:\\Users\\\|/(?:home\|Users)/)[^/\\:\s"']+` | `go_alternation_unicode_000` | `a1a0f26de44628b0` | Open |
| 749 | 3.43× | 511,800 | 149,106 | `ascii_prose` | `([A-Z])([A-Z]+)($\|[A-Z])` | `dotnet_alternation_ascii_anchored_000` | `d70f6256ed7e5261` | Open |
| 750 | 3.43× | 518,365 | 151,090 | `unicode_prose` | `(,?[_ ]+(?:or\|and)[_ ]+)\|(,[ ]*)` | `go_alternation_ascii_000` | `2371a65b07d3ebbe` | Open |
| 751 | 3.42× | 510,353 | 149,118 | `ascii_prose` | `(?i)(^\|[^A-Za-z])liza($\|[^A-Za-z0-9])\|liza-mas/liza` | `go_alternation_unicode_anchored_004` | `4687097e646292b1` | Open |
| 752 | 3.42× | 75,192 | 21,972 | `ascii_prose` | `(homepage.txt)\|(download.txt)` | `dotnet_alternation_unicode_001` | `92d7fbb76878e921` | Open |
| 753 | 3.41× | 8,652 | 2,537 | `a_run_256` | `Category: (.+)$` | `dotnet_repeat_unicode_anchored_004` | `33d84d2133793e3f` | Open |
| 754 | 3.38× | 467 | 138 | `empty` | `(?i)(password\|passwd\|pwd\|secret\|token\|api[_-]?key\|db[_-]?cred)` | `go_alternation_unicode_000` | `9ffd7124a5450da5` | Open |
| 755 | 3.38× | 91,234 | 26,983 | `a_run_65536` | `\$\{[^}]*\}\|\{\{[^}]*\}\}\|\{[A-Za-z0-9_.-]+\}\|%[sdvq]\|__[A-Z0-9_]+__\|\$[A-Z][A-Z0-9_]*` | `go_alternation_unicode_002` | `364458104159b242` | Open |
| 756 | 3.36× | 2,418,180 | 718,641 | `unicode_prose` | `[0-9a-zA-Z]+\|\%\|\+\|\-` | `go_alternation_ascii_000` | `aba0d3a0f7950faf` | Open |
| 757 | 3.36× | 464 | 138 | `empty` | `source[ ]*["]([^"]*)["]` | `dotnet_repeat_unicode_006` | `a7be8f73594ca7e3` | Open |
| 758 | 3.36× | 8,445 | 2,512 | `a_run_256` | `(?:/\|t\.)rss\?.+$` | `dotnet_alternation_unicode_anchored_001` | `c734b44848bff3ce` | Open |
| 759 | 3.36× | 19,529 | 5,819 | `ascii_prose` | `https://github\.com/MudBlazor/MudBlazor/pull/(?<id>\d{3,6})` | `dotnet_repeat_unicode_003` | `99ae9a4d2c6bc981` | Open |
| 760 | 3.36× | 507,006 | 151,102 | `unicode_prose` | `([\s-])Х+([\s\)\]])` | `dotnet_repeat_unicode_001` | `c6d29849cd1e1e3c` | Open |
| 761 | 3.35× | 462 | 138 | `empty` | `(/providers/Microsoft\.Management/managementGroups/[^?/]+)\?api-version` | `dotnet_repeat_unicode_000` | `5346d2ad0af4d3df` | Open |
| 762 | 3.31× | 457 | 138 | `empty` | `(</head\s*>)` | `dotnet_repeat_unicode_000` | `a16670bcdf9f24ec` | Open |
| 763 | 3.29× | 1,092 | 332 | `pattern_text` | `WindowsAzure.Commands.Utilities.dll$` | `dotnet_class_unicode_anchored_000` | `0f1eeffbccf79201` | Open |
| 764 | 3.29× | 27,154 | 8,263 | `unicode_prose` | `\$\{[^}]*\}\|\{\{[^}]*\}\}\|\{[A-Za-z0-9_.-]+\}\|%[sdvq]\|__[A-Z0-9_]+__\|\$[A-Z][A-Z0-9_]*` | `go_alternation_unicode_002` | `364458104159b242` | Open |
| 765 | 3.28× | 26,798 | 8,159 | `ascii_prose` | `\$\{[^}]*\}\|\{\{[^}]*\}\}\|\{[A-Za-z0-9_.-]+\}\|%[sdvq]\|__[A-Z0-9_]+__\|\$[A-Z][A-Z0-9_]*` | `go_alternation_unicode_002` | `364458104159b242` | Open |
| 766 | 3.28× | 4,972 | 1,516 | `pattern_text` | `[^/+]+\+` | `dotnet_repeat_unicode_001` | `0b9a5fb0f9d93dc7` | Open |
| 767 | 3.28× | 729,637 | 222,528 | `alternating` | `^(?<title>.+?)[-_. ]+?[\(\[]?(?<year>\d{4})[\]\)]?` | `dotnet_repeat_unicode_anchored_000` | `384ad8c434d5fadd` | Open |
| 768 | 3.27× | 494,546 | 151,146 | `unicode_prose` | `(^\s+\|\s+$)` | `dotnet_alternation_unicode_anchored_000` | `39c6fa160be222da` | Open |
| 769 | 3.24× | 721,346 | 222,570 | `alternating` | `(^\s+\|\s+$)` | `dotnet_alternation_unicode_anchored_000` | `39c6fa160be222da` | Open |
| 770 | 3.24× | 489,481 | 151,102 | `unicode_prose` | `(\d+(?:\.\d*)?\|\.\d+)e(-?\d+)` | `dotnet_nested_repeat_unicode_000` | `1f309b4ea95096f2` | Open |
| 771 | 3.23× | 5,239 | 1,622 | `pattern_text` | `^(?<title>.+?)[-_. ]+(?<airday>[1-2]\d\|3[01]\|[1-9])(?:th\|st\|rd)[-_. ](?<shortairmonth>jan\|feb\|mar\|apr\|may\|jun\|jul\|aug\|sep\|oct\|nov\|dec)[-_. ](?<airyear>19[4-9]\d` … | `dotnet_alternation_unicode_anchored_000` | `67f606e18f5e1d83` | Open |
| 772 | 3.21× | 70,481 | 21,944 | `ascii_prose` | `(?s)not found:\|could not determine executable` | `go_alternation_ascii_000` | `207119c4e9a03ce0` | Open |
| 773 | 3.21× | 204,865 | 63,806 | `newline_run` | `(?<assemblyName>[\w\.]+)(,\s?Version=(?<assemblyVersion>\d+\.\d+\.\d+\.\d+))?(,\s?Culture=(?<assemblyCulture>\w+))?(,\s?PublicKeyToken=(?<publicKeyToken>\w+))?` | `dotnet_nested_repeat_unicode_000` | `cf5b1e82e3596295` | Open |
| 774 | 3.21× | 204,865 | 63,806 | `space_run` | `(?<assemblyName>[\w\.]+)(,\s?Version=(?<assemblyVersion>\d+\.\d+\.\d+\.\d+))?(,\s?Culture=(?<assemblyCulture>\w+))?(,\s?PublicKeyToken=(?<publicKeyToken>\w+))?` | `dotnet_nested_repeat_unicode_000` | `cf5b1e82e3596295` | Open |
| 775 | 3.20× | 1,742 | 544 | `pattern_text` | `torrents\.php\?id=([0-9]+)` | `dotnet_repeat_ascii_000` | `d78f03e70ebd1ad7` | Open |
| 776 | 3.19× | 8,987,840 | 2,814,262 | `alternating` | `[0-9a-zA-Z]+\|\%\|\+\|\-` | `go_alternation_ascii_000` | `aba0d3a0f7950faf` | Open |
| 777 | 3.19× | 4,210 | 1,319 | `a_run_4096` | `[\/\\]+` | `dotnet_repeat_ascii_000` | `8b48732dd3b5ae5f` | Open |
| 778 | 3.18× | 2,365 | 743 | `pattern_text` | `#define V8_BUILD_NUMBER (\d+)` | `dotnet_repeat_unicode_003` | `ed4827d0f9e2d0da` | Open |
| 779 | 3.18× | 439 | 138 | `empty` | `(srcset)\s*=\s*"(content/[^"]+)"` | `dotnet_repeat_unicode_001` | `dbcb4d778bf40bd1` | Open |
| 780 | 3.18× | 1,415 | 445 | `pattern_text` | `ProjectSection\((.*?)\) = \w*(.*?)EndProjectSection` | `dotnet_repeat_unicode_004` | `d1ecce5209617e27` | Open |
| 781 | 3.14× | 7,974 | 2,537 | `a_run_256` | `(-(trailer\|other\|behindthescenes\|deleted\|featurette\|interview\|scene\|short)\.[^.]+$)` | `dotnet_alternation_unicode_anchored_000` | `774cfe3ded87b4d9` | Open |
| 782 | 3.13× | 200,398 | 64,102 | `literal_dense` | `\b(?:(?<q480p>480p\|640x480\|848x480)\|(?<q576p>576p)\|(?<q720p>720p\|1280x720)\|(?<q1080p>1080p\|1920x1080))\b` | `dotnet_alternation_ascii_anchored_000` | `98c1e5fcf9d4c030` | Open |
| 783 | 3.12× | 5,018,348 | 1,606,948 | `ascii_prose` | `[a-zA-Z]+\|[0-9]+` | `go_alternation_ascii_000` | `bf7592e45893108f` | Open |
| 784 | 3.12× | 11,525 | 3,698 | `literal_sparse` | `\$\{[^}]*\}\|\{\{[^}]*\}\}\|\{[A-Za-z0-9_.-]+\}\|%[sdvq]\|__[A-Z0-9_]+__\|\$[A-Z][A-Z0-9_]*` | `go_alternation_unicode_002` | `364458104159b242` | Open |
| 785 | 3.12× | 11,490 | 3,687 | `literal_dense` | `\$\{[^}]*\}\|\{\{[^}]*\}\}\|\{[A-Za-z0-9_.-]+\}\|%[sdvq]\|__[A-Z0-9_]+__\|\$[A-Z][A-Z0-9_]*` | `go_alternation_unicode_002` | `364458104159b242` | Open |
| 786 | 3.12× | 11,490 | 3,687 | `newline_run` | `\$\{[^}]*\}\|\{\{[^}]*\}\}\|\{[A-Za-z0-9_.-]+\}\|%[sdvq]\|__[A-Z0-9_]+__\|\$[A-Z][A-Z0-9_]*` | `go_alternation_unicode_002` | `364458104159b242` | Open |
| 787 | 3.12× | 11,490 | 3,687 | `space_run` | `\$\{[^}]*\}\|\{\{[^}]*\}\}\|\{[A-Za-z0-9_.-]+\}\|%[sdvq]\|__[A-Z0-9_]+__\|\$[A-Z][A-Z0-9_]*` | `go_alternation_unicode_002` | `364458104159b242` | Open |
| 788 | 3.12× | 11,490 | 3,687 | `zero_run` | `\$\{[^}]*\}\|\{\{[^}]*\}\}\|\{[A-Za-z0-9_.-]+\}\|%[sdvq]\|__[A-Z0-9_]+__\|\$[A-Z][A-Z0-9_]*` | `go_alternation_unicode_002` | `364458104159b242` | Open |
| 789 | 3.12× | 430 | 138 | `empty` | `cache[ ]*["]([^"]*)["]` | `dotnet_repeat_unicode_006` | `5699c1726b9ed124` | Open |
| 790 | 3.10× | 464,391 | 149,702 | `ascii_prose` | `(?:\s\|^\|\(\|\[)([0-9a-zA-Z-_\.]+/[0-9a-zA-Z-_\.]+[#!][0-9]+)(?:\s\|$\|\)\|\]\|[:;,.?!]\s\|[:;,.?!]$)` | `go_alternation_unicode_anchored_003` | `3734f78d177acafc` | Open |
| 791 | 3.09× | 1,572,931 | 508,223 | `a_run_65536` | `(?m)^(\s*--.*\|\s*)$` | `go_alternation_unicode_anchored_002` | `612c3770aa230a87` | Open |
| 792 | 3.09× | 14,409 | 4,666 | `pattern_text` | `[A-Za-z_][A-Za-z0-9_]*(?:\.[A-Za-z_][A-Za-z0-9_]*)*` | `go_nested_repeat_ascii_000` | `1903e1dfed7ec64b` | Open |
| 793 | 3.08× | 196,675 | 63,807 | `zero_run` | `(?m)^(\s*--.*\|\s*)$` | `go_alternation_unicode_anchored_002` | `612c3770aa230a87` | Open |
| 794 | 3.08× | 196,795 | 63,857 | `literal_sparse` | `(?m)^(\s*--.*\|\s*)$` | `go_alternation_unicode_anchored_002` | `612c3770aa230a87` | Open |
| 795 | 3.08× | 196,627 | 63,827 | `literal_dense` | `(?m)^(\s*--.*\|\s*)$` | `go_alternation_unicode_anchored_002` | `612c3770aa230a87` | Open |
| 796 | 3.08× | 2,893 | 940 | `pattern_text` | `# <Populate start>[\s\S\n\r]*# <Populate end>` | `dotnet_repeat_unicode_005` | `98b85239b6a6c5dc` | Open |
| 797 | 3.08× | 464,743 | 151,102 | `unicode_prose` | `(?i)(^\|[^[:alnum:]_-])(drive\|submit)([^[:alnum:]_-]\|$)` | `go_alternation_unicode_anchored_000` | `14e2b0baa76cd9a3` | Open |
| 798 | 3.08× | 684,485 | 222,582 | `alternating` | `^(?<name>.+?)(\sv(?<volume>[0-9]+))?(\sc(?<chapter>[0-9]+))?$` | `dotnet_nested_repeat_unicode_anchored_000` | `bf80febf560deb08` | Open |
| 799 | 3.07× | 19,530 | 6,359 | `ascii_prose` | `torrentleech\.org/rss/download/[0-9]+/(?<secret>[0-9a-z]+)` | `dotnet_repeat_ascii_000` | `fb6c2a890d57537e` | Open |
| 800 | 3.07× | 98,371 | 32,063 | `a_run_4096` | `(?m)^(\s*--.*\|\s*)$` | `go_alternation_unicode_anchored_002` | `612c3770aa230a87` | Open |
| 801 | 3.07× | 3,942 | 1,285 | `pattern_text` | `(?:const\|let\|var)\s*\{([^}]*)\}\s*=\s*(use[A-Z]\w*)\s*\(` | `go_alternation_unicode_002` | `e090092487a530da` | Open |
| 802 | 3.06× | 10,568 | 3,449 | `a_run_256` | `\b` | `go_assertion_ascii_anchored_002` | `09505e07b5de991b` | Open |
| 803 | 3.06× | 10,568 | 3,449 | `a_run_256` | `(?i)\b` | `go_assertion_ascii_anchored_002` | `cb7b29ab035ac0ec` | Open |
| 804 | 3.06× | 684,182 | 223,591 | `alternating` | `(?<os>\w+)-(?<arch>\w+)-(?<int>\w+)\.(?<package>\w+)` | `dotnet_repeat_unicode_000` | `be2be350a027f81a` | Open |
| 805 | 3.06× | 680,300 | 222,528 | `alternating` | `^(\s*(?<file>.*)?\((?<line>\d*)(,(?<column>\d*))?\)\s+)?:\s*(?<level>Error\|Warning)?\s*(?<number>.*):\s(?<message>.*)` | `dotnet_nested_repeat_unicode_anchored_001` | `7474686bebff1404` | Open |
| 806 | 3.06× | 680,314 | 222,582 | `alternating` | `^\{\.?([^{}]+)\}$\|^\.?([^{}]+)$` | `go_alternation_unicode_anchored_002` | `add9a269b274b9a3` | Open |
| 807 | 3.05× | 7,635,934 | 2,502,933 | `alternating` | `\b[a-z][a-z0-9]*(?:_[a-z0-9]+)+\b` | `go_nested_repeat_ascii_anchored_001` | `29f2739671e16800` | Open |
| 808 | 3.04× | 1,881 | 618 | `pattern_text` | `(?:dis[ck])(?:[-_. ]\d+[-_. ])(?:(?:(?:480\|720\|1080\|2160)[ip]\|)[-_. ])?(?:Blu\-?ray)` | `dotnet_alternation_unicode_000` | `d2295a43c245e008` | Open |
| 809 | 3.04× | 19,569 | 6,439 | `unicode_prose` | `torrentleech\.org/rss/download/[0-9]+/(?<secret>[0-9a-z]+)` | `dotnet_repeat_ascii_000` | `fb6c2a890d57537e` | Open |
| 810 | 3.03× | 19,272 | 6,359 | `ascii_prose` | `(?:sharewood)\.[a-z]{2,3}/api/(?<secret>[a-z0-9]{16,})/` | `dotnet_repeat_ascii_000` | `ffd8dc56a550d612` | Open |
| 811 | 3.00× | 24,543,533 | 8,169,949 | `unicode_prose` | `(?i)\b\S+\.(?:rpp\|lua\|ini\|cfg\|conf)\b` | `go_alternation_unicode_anchored_002` | `70c829444e66c4ec` | Open |
| 812 | 3.00× | 19,311 | 6,439 | `unicode_prose` | `(?:sharewood)\.[a-z]{2,3}/api/(?<secret>[a-z0-9]{16,})/` | `dotnet_repeat_ascii_000` | `ffd8dc56a550d612` | Open |
| 813 | 2.99× | 412 | 138 | `empty` | `time=\s*(\d+:\d+:\d+\.\d+)\s*bitrate=` | `dotnet_repeat_unicode_005` | `ca493d0f29b3c910` | Open |
| 814 | 2.98× | 190,264 | 63,888 | `literal_dense` | `(?i)(\b(ERROR\|ERR\|FATAL\|PANIC\|EXCEPTION\|TRACEBACK\|FAIL\|FAILED\|FAILURE\|WARN\|WARNING)\b\|[A-Za-z]+Error\b\|[A-Za-z]+Exception\b\|^\s+at\s\|^\s+File "\|\.go:\d+\|:\d+:\d` … | `go_alternation_unicode_anchored_000` | `d1f4f4ae997d344d` | Open |
| 815 | 2.97× | 1,507,562 | 508,284 | `a_run_65536` | `golang\.org/x/\|github\.com/syncthing\|^[^.]+(/\|$)` | `go_alternation_unicode_anchored_004` | `9e767f3159a168c2` | Open |
| 816 | 2.97× | 448,206 | 151,158 | `unicode_prose` | `^\{\.?([^{}]+)\}$\|^\.?([^{}]+)$` | `go_alternation_unicode_anchored_002` | `add9a269b274b9a3` | Open |
| 817 | 2.96× | 2,045 | 690 | `pattern_text` | `(^\s*[-*]\s\[[xX]\]\s.)\|(\n\s*[-*]\s\[[xX]\]\s.)` | `go_alternation_unicode_anchored_004` | `fa08f7428aae0c83` | Open |
| 818 | 2.96× | 659,690 | 222,588 | `alternating` | `golang\.org/x/\|github\.com/syncthing\|^[^.]+(/\|$)` | `go_alternation_unicode_anchored_004` | `9e767f3159a168c2` | Open |
| 819 | 2.96× | 3,762 | 1,270 | `pattern_text` | `^\s*(?<ORIGIN>(?<FILENAME>.*):(?<LOCATION>(?<LINE>[0-9]*):(?<COLUMN>[0-9]*))):(?<CATEGORY> error\| warning):(?<TEXT>.*)` | `dotnet_alternation_unicode_anchored_000` | `191e9e18592cc9fd` | Open |
| 820 | 2.96× | 1,951 | 659 | `pattern_text` | `<script\s+type="importmap"\s*>\s*</script>` | `dotnet_repeat_unicode_005` | `4dbfb6718a60010e` | Open |
| 821 | 2.95× | 188,650 | 63,868 | `newline_run` | `golang\.org/x/\|github\.com/syncthing\|^[^.]+(/\|$)` | `go_alternation_unicode_anchored_004` | `9e767f3159a168c2` | Open |
| 822 | 2.95× | 188,650 | 63,868 | `space_run` | `golang\.org/x/\|github\.com/syncthing\|^[^.]+(/\|$)` | `go_alternation_unicode_anchored_004` | `9e767f3159a168c2` | Open |
| 823 | 2.95× | 188,650 | 63,868 | `zero_run` | `golang\.org/x/\|github\.com/syncthing\|^[^.]+(/\|$)` | `go_alternation_unicode_anchored_004` | `9e767f3159a168c2` | Open |
| 824 | 2.95× | 188,857 | 63,949 | `literal_sparse` | `golang\.org/x/\|github\.com/syncthing\|^[^.]+(/\|$)` | `go_alternation_unicode_anchored_004` | `9e767f3159a168c2` | Open |
| 825 | 2.95× | 188,604 | 63,888 | `literal_dense` | `golang\.org/x/\|github\.com/syncthing\|^[^.]+(/\|$)` | `go_alternation_unicode_anchored_004` | `9e767f3159a168c2` | Open |
| 826 | 2.95× | 2,629 | 891 | `ascii_prose` | `^(?<title>.+?)[-_. ]+?[\(\[]?(?<year>\d{4})[\]\)]?` | `dotnet_repeat_unicode_anchored_000` | `384ad8c434d5fadd` | Open |
| 827 | 2.95× | 6,393 | 2,168 | `pattern_text` | `(?i)(password\|passwd\|pwd\|secret\|token\|api[_-]?key\|db[_-]?cred)` | `go_alternation_unicode_000` | `9ffd7124a5450da5` | Open |
| 828 | 2.95× | 2,460,418 | 834,497 | `literal_dense` | `\b(go (test\|build\|vet\|run\|mod\|get\|install\|generate\|work\|clean)\|brew (install\|upgrade\|uninstall\|reinstall\|tap)\|golangci-lint\|gofmt\|pytest\|python3? -m\|uv (run\|pip` … | `go_alternation_ascii_anchored_001` | `9d2b9d5fe029d5e2` | Open |
| 829 | 2.94× | 1,879 | 639 | `pattern_text` | ` (open\|write\|read) .+[\\/].+[\\/]index[^\\/]+[\\/][^\\/]+:  ` | `go_alternation_unicode_000` | `fee8e10c9e5afc00` | Open |
| 830 | 2.94× | 444,280 | 151,102 | `unicode_prose` | `(\d+)\s*(pi\|e)` | `dotnet_alternation_unicode_000` | `03cf6aa9b968cf2f` | Open |
| 831 | 2.94× | 94,442 | 32,124 | `a_run_4096` | `golang\.org/x/\|github\.com/syncthing\|^[^.]+(/\|$)` | `go_alternation_unicode_anchored_004` | `9e767f3159a168c2` | Open |
| 832 | 2.94× | 20,580 | 7,004 | `a_run_65536` | `\\.(<letter>\\w)` | `dotnet_class_unicode_000` | `ed501256ff2e2899` | Open |
| 833 | 2.93× | 20,583 | 7,013 | `a_run_65536` | `\b(?:ERR\|ERROR\|ERRCODE)[_-][A-Z0-9_]{2,}\b` | `go_alternation_ascii_anchored_001` | `14596387b2624af9` | Open |
| 834 | 2.93× | 2,398 | 819 | `unicode_prose` | `^(?<title>.+?)[-_. ]+?[\(\[]?(?<year>\d{4})[\]\)]?` | `dotnet_repeat_unicode_anchored_000` | `384ad8c434d5fadd` | Open |
| 835 | 2.92× | 36,119 | 12,372 | `ascii_prose` | `((?:\b\|_)(?:IMAX\|3D\|SDR\|HDR\|DV)(?:\b\|_))` | `dotnet_alternation_ascii_anchored_000` | `7a3bcbf00509f5c5` | Open |
| 836 | 2.92× | 64,946 | 22,260 | `unicode_prose` | `\b(?:(?<x264>x264)\|(?<h264>h264)\|(?<xvidhd>XvidHD)\|(?<xvid>Xvid)\|(?<divx>divx))\b` | `dotnet_alternation_ascii_anchored_000` | `0a2ecea4c04dd495` | Open |
| 837 | 2.92× | 440,819 | 151,102 | `unicode_prose` | `(?:\s\|^\|\(\|\[)([0-9a-f]{7,64})(?:\s\|$\|\)\|\]\|[.,:](\s\|$))` | `go_alternation_unicode_anchored_004` | `cef95c28538a9834` | Open |
| 838 | 2.91× | 1,265 | 434 | `pattern_text` | `GlobalSection\((.*?)\) = \w*(.*?)EndGlobalSection` | `dotnet_repeat_unicode_004` | `dfcb88912922c70f` | Open |
| 839 | 2.91× | 1,204 | 414 | `pattern_text` | `(0[xX][\da-fA-F]+\|0[bB][0-9]+\|0[oO][0-9]+)` | `dotnet_alternation_unicode_000` | `66f1b6ccd7b96547` | Open |
| 840 | 2.91× | 1,572,811 | 541,097 | `a_run_65536` | `File Size: (.+?)s?$` | `dotnet_repeat_unicode_anchored_004` | `10b5e9f3435a0b05` | Open |
| 841 | 2.90× | 2,855 | 983 | `pattern_text` | `(?<role>system\|assistant\|user\|function\|developer):\s+` | `dotnet_alternation_unicode_000` | `ffc0e007a13d2b5b` | Open |
| 842 | 2.90× | 688,075 | 236,969 | `alternating` | `File Size: (.+?)s?$` | `dotnet_repeat_unicode_anchored_004` | `10b5e9f3435a0b05` | Open |
| 843 | 2.90× | 400 | 138 | `empty` | `Id="[^"]*"` | `dotnet_repeat_unicode_005` | `55a50d76e11710fb` | Open |
| 844 | 2.89× | 196,651 | 68,042 | `literal_sparse` | `File Size: (.+?)s?$` | `dotnet_repeat_unicode_anchored_004` | `10b5e9f3435a0b05` | Open |
| 845 | 2.89× | 196,555 | 68,009 | `literal_dense` | `File Size: (.+?)s?$` | `dotnet_repeat_unicode_anchored_004` | `10b5e9f3435a0b05` | Open |
| 846 | 2.89× | 196,555 | 68,009 | `space_run` | `File Size: (.+?)s?$` | `dotnet_repeat_unicode_anchored_004` | `10b5e9f3435a0b05` | Open |
| 847 | 2.89× | 196,555 | 68,009 | `zero_run` | `File Size: (.+?)s?$` | `dotnet_repeat_unicode_anchored_004` | `10b5e9f3435a0b05` | Open |
| 848 | 2.88× | 36,078 | 12,532 | `unicode_prose` | `((?:\b\|_)(?:IMAX\|3D\|SDR\|HDR\|DV)(?:\b\|_))` | `dotnet_alternation_ascii_anchored_000` | `7a3bcbf00509f5c5` | Open |
| 849 | 2.88× | 2,131 | 741 | `pattern_text` | `(?i)([A-Z]:\\Users\\\|/(?:home\|Users)/)[^/\\:\s"']+` | `go_alternation_unicode_000` | `a1a0f26de44628b0` | Open |
| 850 | 2.87× | 1,830 | 637 | `pattern_text` | `time=\s*(\d+:\d+:\d+\.\d+)\s*bitrate=` | `dotnet_repeat_unicode_005` | `ca493d0f29b3c910` | Open |
| 851 | 2.87× | 98,251 | 34,217 | `a_run_4096` | `File Size: (.+?)s?$` | `dotnet_repeat_unicode_anchored_004` | `10b5e9f3435a0b05` | Open |
| 852 | 2.86× | 5,794 | 2,023 | `a_run_4096` | `\$\{[^}]*\}\|\{\{[^}]*\}\}\|\{[A-Za-z0-9_.-]+\}\|%[sdvq]\|__[A-Z0-9_]+__\|\$[A-Z][A-Z0-9_]*` | `go_alternation_unicode_002` | `364458104159b242` | Open |
| 853 | 2.85× | 62,705 | 21,972 | `ascii_prose` | `[/\\]((?:\.\.\|node_modules)[/\\][\w@][\w@./\\-]*)` | `go_alternation_unicode_000` | `2b6c5bc828fa1a3a` | Open |
| 854 | 2.85× | 243,753 | 85,447 | `ascii_prose` | `\b(?:19\|20\|21)\d{2}\b` | `dotnet_alternation_unicode_anchored_001` | `79088155b7a24482` | Open |
| 855 | 2.84× | 2,554 | 898 | `unicode_prose` | `` ^[^`].*?[`]+.*?[^`]$\|^[`].*[`]+.*[`]$\|^[`]+.*[^`]$\|^[^`].*[`]+$ `` | `go_alternation_unicode_anchored_002` | `982abe3ced31a469` | Open |
| 856 | 2.84× | 1,520 | 535 | `pattern_text` | `(?:\[?[SsEe]\d{2,4}){1,2}\]?` | `dotnet_nested_repeat_unicode_000` | `aaa750dbf1b47004` | Open |
| 857 | 2.84× | 1,441,860 | 508,212 | `a_run_65536` | `^.*?\/\s*` | `dotnet_repeat_unicode_anchored_001` | `86703ca61ff36b48` | Open |
| 858 | 2.84× | 1,441,854 | 508,260 | `a_run_65536` | `^[a-zA-Z][a-zA-Z0-9_]*(\.[a-zA-Z][a-zA-Z0-9_]*)*$` | `go_nested_repeat_ascii_anchored_000` | `ec0bac65e677e9c6` | Open |
| 859 | 2.84× | 1,872 | 660 | `a_run_256` | `(?i)\b(?:is\|type):(?:pr\|pull-?request)\b` | `go_alternation_unicode_anchored_003` | `5ebf1ac775da4d7c` | Open |
| 860 | 2.84× | 630,939 | 222,526 | `alternating` | `(?:\s\|^\|\(\|\[)([0-9a-f]{7,64})(?:\s\|$\|\)\|\]\|[.,:](\s\|$))` | `go_alternation_unicode_anchored_004` | `cef95c28538a9834` | Open |
| 861 | 2.83× | 1,394 | 492 | `pattern_text` | `([A-Z])([A-Z]+)($\|[A-Z])` | `dotnet_alternation_ascii_anchored_000` | `d70f6256ed7e5261` | Open |
| 862 | 2.83× | 2,042 | 721 | `pattern_text` | `(^\s*[-*]\s\[[\sxX]\]\s.)\|(\n\s*[-*]\s\[[\sxX]\]\s.)` | `go_alternation_unicode_anchored_004` | `8087cd5f3a2137dd` | Open |
| 863 | 2.83× | 1,965 | 695 | `pattern_text` | `(?<os>\w+)-(?<arch>\w+)-(?<int>\w+)\.(?<package>\w+)` | `dotnet_repeat_unicode_000` | `be2be350a027f81a` | Open |
| 864 | 2.83× | 180,345 | 63,794 | `space_run` | `(,?[_ ]+(?:or\|and)[_ ]+)\|(,[ ]*)` | `go_alternation_ascii_000` | `2371a65b07d3ebbe` | Open |
| 865 | 2.83× | 180,402 | 63,834 | `literal_sparse` | `^.*?\/\s*` | `dotnet_repeat_unicode_anchored_001` | `86703ca61ff36b48` | Open |
| 866 | 2.83× | 180,292 | 63,796 | `zero_run` | `^.*?\/\s*` | `dotnet_repeat_unicode_anchored_001` | `86703ca61ff36b48` | Open |
| 867 | 2.83× | 180,248 | 63,788 | `literal_dense` | `^.*?\/\s*` | `dotnet_repeat_unicode_anchored_001` | `86703ca61ff36b48` | Open |
| 868 | 2.82× | 180,286 | 63,844 | `literal_dense` | `^[a-zA-Z][a-zA-Z0-9_]*(\.[a-zA-Z][a-zA-Z0-9_]*)*$` | `go_nested_repeat_ascii_anchored_000` | `ec0bac65e677e9c6` | Open |
| 869 | 2.82× | 180,330 | 63,867 | `literal_sparse` | `^[a-zA-Z][a-zA-Z0-9_]*(\.[a-zA-Z][a-zA-Z0-9_]*)*$` | `go_nested_repeat_ascii_anchored_000` | `ec0bac65e677e9c6` | Open |
| 870 | 2.82× | 180,488 | 63,983 | `literal_dense` | `Season\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `c017bec919529a96` | Open |
| 871 | 2.82× | 2,088 | 741 | `pattern_text` | `Commit Hash: (<developer build>)\|([0-9a-fA-F]{40})` | `dotnet_alternation_ascii_000` | `e9a85a6250d8c3de` | Open |
| 872 | 2.82× | 419,941 | 149,118 | `ascii_prose` | `(?im)\s+(where\|group\s+by\|having\|order\|limit\|with)\s+?` | `go_alternation_unicode_000` | `3de74207e45bbd8a` | Open |
| 873 | 2.81× | 180,342 | 64,095 | `literal_dense` | `^sqlite://file:.+\?.*&?mode=memory($\|&.*)\|sqlite://(file:)?:memory:\?.*$\|^(:memory:\|memory)$` | `go_alternation_unicode_anchored_004` | `00bd71aca62f2635` | Open |
| 874 | 2.81× | 90,180 | 32,052 | `a_run_4096` | `^.*?\/\s*` | `dotnet_repeat_unicode_anchored_001` | `86703ca61ff36b48` | Open |
| 875 | 2.81× | 90,174 | 32,100 | `a_run_4096` | `^[a-zA-Z][a-zA-Z0-9_]*(\.[a-zA-Z][a-zA-Z0-9_]*)*$` | `go_nested_repeat_ascii_anchored_000` | `ec0bac65e677e9c6` | Open |
| 876 | 2.80× | 180,280 | 64,456 | `zero_run` | `` (?m)(?:[ @("`]\|^) `` | `go_alternation_ascii_anchored_001` | `b7f90570c6866fd2` | Open |
| 877 | 2.79× | 926 | 332 | `literal_dense` | `\[(\d{4})\]$` | `dotnet_repeat_unicode_anchored_004` | `ffa60dc928fe0812` | Open |
| 878 | 2.79× | 926 | 332 | `literal_sparse` | `\[(\d{4})\]$` | `dotnet_repeat_unicode_anchored_004` | `ffa60dc928fe0812` | Open |
| 879 | 2.79× | 926 | 332 | `newline_run` | `\[(\d{4})\]$` | `dotnet_repeat_unicode_anchored_004` | `ffa60dc928fe0812` | Open |
| 880 | 2.79× | 926 | 332 | `zero_run` | `\[(\d{4})\]$` | `dotnet_repeat_unicode_anchored_004` | `ffa60dc928fe0812` | Open |
| 881 | 2.79× | 926 | 332 | `literal_dense` | `\(\d{4}\)$` | `dotnet_repeat_unicode_anchored_005` | `573b5cba01912312` | Open |
| 882 | 2.79× | 926 | 332 | `literal_sparse` | `\(\d{4}\)$` | `dotnet_repeat_unicode_anchored_005` | `573b5cba01912312` | Open |
| 883 | 2.79× | 926 | 332 | `newline_run` | `\(\d{4}\)$` | `dotnet_repeat_unicode_anchored_005` | `573b5cba01912312` | Open |
| 884 | 2.79× | 926 | 332 | `zero_run` | `\(\d{4}\)$` | `dotnet_repeat_unicode_anchored_005` | `573b5cba01912312` | Open |
| 885 | 2.78× | 2,000,900 | 718,641 | `unicode_prose` | `[a-zA-Z]+\|[0-9]+` | `go_alternation_ascii_000` | `bf7592e45893108f` | Open |
| 886 | 2.78× | 415,163 | 149,118 | `ascii_prose` | `(?im)\s+(full\s+outer\s+join\|left\s+outer\s+join\|right\s+outer\s+join\|full\s+join\|cross\s+join\|inner\s+join\|outer\s+join\|left\s+join\|right\s+join\|join)\s+?` | `go_alternation_unicode_000` | `b369c225a432204b` | Open |
| 887 | 2.78× | 945 | 340 | `literal_dense` | `\bE(\d{2,4}[A-Za-z]?)$` | `dotnet_repeat_unicode_anchored_004` | `b6817650a25f53ba` | Open |
| 888 | 2.78× | 945 | 340 | `literal_sparse` | `\bE(\d{2,4}[A-Za-z]?)$` | `dotnet_repeat_unicode_anchored_004` | `b6817650a25f53ba` | Open |
| 889 | 2.78× | 945 | 340 | `literal_dense` | `\bS(\d{2,4})E(\d{2,4}[A-Za-z]?)$` | `dotnet_repeat_unicode_anchored_004` | `488bda679e60531e` | Open |
| 890 | 2.78× | 945 | 340 | `literal_sparse` | `\bS(\d{2,4})E(\d{2,4}[A-Za-z]?)$` | `dotnet_repeat_unicode_anchored_004` | `488bda679e60531e` | Open |
| 891 | 2.78× | 9,060 | 3,260 | `alternating` | `\\.(<letter>\\w)` | `dotnet_class_unicode_000` | `ed501256ff2e2899` | Open |
| 892 | 2.78× | 2,464 | 887 | `unicode_prose` | `^.*?\/\s*` | `dotnet_repeat_unicode_anchored_001` | `86703ca61ff36b48` | Open |
| 893 | 2.77× | 9,063 | 3,269 | `alternating` | `\b(?:ERR\|ERROR\|ERRCODE)[_-][A-Z0-9_]{2,}\b` | `go_alternation_ascii_anchored_001` | `14596387b2624af9` | Open |
| 894 | 2.77× | 920 | 332 | `space_run` | `\[(\d{4})\]$` | `dotnet_repeat_unicode_anchored_004` | `ffa60dc928fe0812` | Open |
| 895 | 2.77× | 920 | 332 | `space_run` | `\(\d{4}\)$` | `dotnet_repeat_unicode_anchored_005` | `573b5cba01912312` | Open |
| 896 | 2.76× | 1,524 | 553 | `pattern_text` | `\/ch([0-9]+)-?([0-9]*)` | `dotnet_repeat_ascii_000` | `1389d30724d2a3ae` | Open |
| 897 | 2.75× | 936 | 340 | `zero_run` | `-?id\d?}?$` | `dotnet_repeat_unicode_anchored_004` | `a990a1b4784b942b` | Open |
| 898 | 2.75× | 207,377 | 75,390 | `ascii_prose` | `[-._]{2,}\|[-._]$` | `go_alternation_ascii_anchored_001` | `5bc9eff5165f2edb` | Open |
| 899 | 2.75× | 207,193 | 75,414 | `unicode_prose` | `[-._]{2,}\|[-._]$` | `go_alternation_ascii_anchored_001` | `5bc9eff5165f2edb` | Open |
| 900 | 2.75× | 379 | 138 | `empty` | `(xmlns:?[^=]*=["][^"]*["])` | `dotnet_repeat_unicode_000` | `31a4f054d7d0b267` | Open |
| 901 | 2.75× | 3,745 | 1,364 | `pattern_text` | `(?<full>\n    (?: [A-Za-z]: )? (?: [\\/][^\\/:*?""<>\|\s]+ )+       # drive-rooted or UNC-like\n  \|     [^\\/:*?""<>\|\s]+ (?: [\\/][^\\/:*?""<>\|\s]+ )+  # relati` … | `dotnet_nested_repeat_unicode_000` | `fe2139fd01086408` | Open |
| 902 | 2.74× | 2,138 | 779 | `a_run_4096` | `\b(H\.?264)\b` | `dotnet_repeat_ascii_anchored_001` | `cc2f9817cd6f4f1f` | Open |
| 903 | 2.74× | 2,138 | 779 | `a_run_4096` | `\b(H\.?265)\b` | `dotnet_repeat_ascii_anchored_001` | `5908a220184b8dde` | Open |
| 904 | 2.72× | 601,600 | 221,247 | `unicode_prose` | `\d.\d.\d` | `go_class_unicode_000` | `159699df8dc05d55` | Open |
| 905 | 2.71× | 2,426 | 896 | `ascii_prose` | `^(?<title>.+?)(?:\W\|_.)?[\(\[]?(?<year>\d{4})[\]\)]?` | `dotnet_alternation_unicode_anchored_000` | `586f14af93a01bec` | Open |
| 906 | 2.71× | 602,274 | 222,582 | `alternating` | `^(.*\s.*?)(\\*)$` | `dotnet_repeat_unicode_anchored_000` | `d36b0318c3209105` | Open |
| 907 | 2.70× | 1,918 | 710 | `pattern_text` | `Сезон\s*[:]*\s+(\d+).+(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)\s*з\s*([\w?])` | `dotnet_nested_repeat_unicode_001` | `24e4f6a0f7697b32` | Open |
| 908 | 2.70× | 918 | 340 | `newline_run` | `(\r\n)+## Installer Hashes(\r\n.*)+$` | `dotnet_nested_repeat_unicode_anchored_001` | `fc00a3c0bda61817` | Open |
| 909 | 2.70× | 172,245 | 63,810 | `space_run` | `(?i)^\s*\*?\s*([-_]{5,}\|-{2,}.+-{2,}\|original message\|forwarded message)\s*\*?\s*$` | `go_alternation_unicode_anchored_001` | `55e8ba682563b6ce` | Open |
| 910 | 2.70× | 172,094 | 63,806 | `space_run` | `([^"'>/=\s\p{Cc}]+)(?:\s*=\s*(?:"(.*?)"\|'(.*?)'\|([^'">\s]+)))?` | `dotnet_nested_repeat_unicode_000` | `70fcb6d9a48ad431` | Open |
| 911 | 2.70× | 6,211 | 2,303 | `a_run_256` | `(?m)^(\s*--.*\|\s*)$` | `go_alternation_unicode_anchored_002` | `612c3770aa230a87` | Open |
| 912 | 2.70× | 172,075 | 63,830 | `literal_dense` | `^(?:.*Request\|Completion\|UpdateRef\|ParentExecution\|WorkflowState\|ExecutionInfo\|ExecutionState)$` | `go_alternation_unicode_anchored_002` | `fcea743e7a0a8a03` | Open |
| 913 | 2.70× | 172,109 | 63,862 | `space_run` | `^(.*\s.*?)(\\*)$` | `dotnet_repeat_unicode_anchored_000` | `d36b0318c3209105` | Open |
| 914 | 2.69× | 172,103 | 63,862 | `zero_run` | `^(%\|ceil\s*\(\|floor\s*\(\|exp\s*\(\|max\s*\(\|min\s*\(\|abs\s*\(\|log(?:2\|10)?\s*\(\|ln\s*\(\|sqrt\s*\(\|pow\s*\(\|factorial\s*\(\|sign\s*\(\|round\s*\(\|rand\s*\(\)\|randi\` … | `dotnet_nested_repeat_unicode_anchored_000` | `7e1f61291ac7eef7` | Open |
| 915 | 2.68× | 1,216 | 453 | `pattern_text` | `[\(\[\{]REQ(UEST(ED)?)?[\)\]\}]` | `dotnet_nested_repeat_ascii_000` | `3e9da2787baf0bc0` | Open |
| 916 | 2.68× | 1,572 | 586 | `pattern_text` | `(.+)\b\d{4}(\.\d{2}\.\d{2})?\b` | `dotnet_nested_repeat_unicode_anchored_000` | `26ff791837ea00a9` | Open |
| 917 | 2.67× | 594,524 | 222,526 | `alternating` | `(?im)\s+(where\|group\s+by\|having\|order\|limit\|with)\s+?` | `go_alternation_unicode_000` | `3de74207e45bbd8a` | Open |
| 918 | 2.67× | 924 | 346 | `literal_dense` | `Microsoft.Azure.PowerShell.Cmdlets.[^.]+.dll$` | `dotnet_repeat_unicode_anchored_005` | `efeec461979e34dc` | Open |
| 919 | 2.67× | 614,280 | 230,306 | `pattern_text` | `(?i)(?:\b(?:analysis\|commentary\|final\|assistant\|user)\s+to\s*=\s*(?:functions\.[a-z0-9_-]+\|[a-z_]+)\|\bto\s*=\s*(?:functions\.[a-z0-9_-]+\|analysis\|commentary\|fin` … | `go_alternation_unicode_anchored_004` | `e5f4e9cbb1af0f8c` | Open |
| 920 | 2.67× | 2,394 | 898 | `ascii_prose` | `^(?<name>.+?)(\sv(?<volume>[0-9]+))?(\sc(?<chapter>[0-9]+))?$` | `dotnet_nested_repeat_unicode_anchored_000` | `bf80febf560deb08` | Open |
| 921 | 2.66× | 2,179 | 819 | `unicode_prose` | `^(?<title>.+?)(?:\W\|_.)?[\(\[]?(?<year>\d{4})[\]\)]?` | `dotnet_alternation_unicode_anchored_000` | `586f14af93a01bec` | Open |
| 922 | 2.66× | 6,180 | 2,324 | `unicode_prose` | `\\.(<letter>\\w)` | `dotnet_class_unicode_000` | `ed501256ff2e2899` | Open |
| 923 | 2.66× | 2,892 | 1,089 | `pattern_text` | `\b(?:CIF\|NIF)\s*[:#]?\s*[A-HJ-NP-SUVW]\d{7}[0-9A-J]\b` | `go_alternation_unicode_anchored_003` | `7f1c43086e4ef4ce` | Open |
| 924 | 2.65× | 936 | 353 | `zero_run` | `S(?<season>\d{1,3})(?:E(?<episode>\d{1,3}))?$` | `dotnet_nested_repeat_unicode_anchored_001` | `61d3a246b4316256` | Open |
| 925 | 2.65× | 6,183 | 2,333 | `unicode_prose` | `\b(?:ERR\|ERROR\|ERRCODE)[_-][A-Z0-9_]{2,}\b` | `go_alternation_ascii_anchored_001` | `14596387b2624af9` | Open |
| 926 | 2.65× | 6,100 | 2,304 | `ascii_prose` | `\\.(<letter>\\w)` | `dotnet_class_unicode_000` | `ed501256ff2e2899` | Open |
| 927 | 2.64× | 6,103 | 2,313 | `ascii_prose` | `\b(?:ERR\|ERROR\|ERRCODE)[_-][A-Z0-9_]{2,}\b` | `go_alternation_ascii_anchored_001` | `14596387b2624af9` | Open |
| 928 | 2.63× | 1,153 | 438 | `pattern_text` | `([a-z]+)([A-Z])` | `dotnet_repeat_ascii_000` | `1494b6db462883e8` | Open |
| 929 | 2.63× | 168,020 | 63,837 | `literal_sparse` | `(?i)(^\|[^A-Za-z])liza($\|[^A-Za-z0-9])\|liza-mas/liza` | `go_alternation_unicode_anchored_004` | `4687097e646292b1` | Open |
| 930 | 2.63× | 2,055 | 782 | `ascii_prose` | `^(?<scheme>[a-zA-Z][a-zA-Z0-9+._\-]+:/{0,2})??[^/\\]*@` | `dotnet_nested_repeat_unicode_anchored_001` | `acaddc61d9c624ea` | Open |
| 931 | 2.62× | 362 | 138 | `empty` | `tt(\d+)` | `dotnet_repeat_unicode_003` | `ba40a0675615148f` | Open |
| 932 | 2.61× | 938 | 359 | `literal_dense` | `^\s*async\s+\([^)]*\)\s*=>` | `dotnet_repeat_unicode_anchored_001` | `4f4d8f9d7f0053ae` | Open |
| 933 | 2.60× | 166,263 | 63,920 | `literal_sparse` | `([a-fA-F0-9]{9,}\|([^\/])+\.([^\/]){2,}\|((n\|k\|u\|L\|t\|S)[a-zA-Z0-9]{5,}(CNTRL\|Djz1H\|LV5CY\|mxgaY\|jNy1b))\|(([^\/])+\@passkey))` | `go_alternation_unicode_000` | `36f82b26127026e4` | Open |
| 934 | 2.60× | 8,444 | 3,251 | `pattern_text` | `[0-9a-zA-Z]+\|\%\|\+\|\-` | `go_alternation_ascii_000` | `aba0d3a0f7950faf` | Open |
| 935 | 2.59× | 4,638 | 1,789 | `pattern_text` | `[a-zA-Z]+\|[0-9]+` | `go_alternation_ascii_000` | `bf7592e45893108f` | Open |
| 936 | 2.59× | 6,122 | 2,364 | `a_run_256` | `golang\.org/x/\|github\.com/syncthing\|^[^.]+(/\|$)` | `go_alternation_unicode_anchored_004` | `9e767f3159a168c2` | Open |
| 937 | 2.59× | 945 | 365 | `zero_run` | `\bE(\d{2,4}[A-Za-z]?)$` | `dotnet_repeat_unicode_anchored_004` | `b6817650a25f53ba` | Open |
| 938 | 2.59× | 945 | 365 | `zero_run` | `\bS(\d{2,4})E(\d{2,4}[A-Za-z]?)$` | `dotnet_repeat_unicode_anchored_004` | `488bda679e60531e` | Open |
| 939 | 2.58× | 889,269 | 344,170 | `literal_dense` | `(?i)(password\|passwd\|pwd\|secret\|token\|api[_-]?key\|db[_-]?cred)` | `go_alternation_unicode_000` | `9ffd7124a5450da5` | Open |
| 940 | 2.58× | 384,764 | 149,156 | `ascii_prose` | `^(?<siteName>[^\(]+)/(?<slotName>[^\)]+)$` | `dotnet_repeat_unicode_anchored_000` | `52cf10f4bbb8c02a` | Open |
| 941 | 2.58× | 1,310,774 | 508,226 | `a_run_65536` | `` ^[^`].*?[`]+.*?[^`]$\|^[`].*[`]+.*[`]$\|^[`]+.*[^`]$\|^[^`].*[`]+$ `` | `go_alternation_unicode_anchored_002` | `982abe3ced31a469` | Open |
| 942 | 2.58× | 573,675 | 222,526 | `alternating` | `([a-fA-F0-9]{9,}\|([^\/])+\.([^\/]){2,}\|((n\|k\|u\|L\|t\|S)[a-zA-Z0-9]{5,}(CNTRL\|Djz1H\|LV5CY\|mxgaY\|jNy1b))\|(([^\/])+\@passkey))` | `go_alternation_unicode_000` | `36f82b26127026e4` | Open |
| 943 | 2.58× | 1,310,776 | 508,872 | `a_run_65536` | `` (?m)(?:[ @("`]\|^) `` | `go_alternation_ascii_anchored_001` | `b7f90570c6866fd2` | Open |
| 944 | 2.57× | 939 | 365 | `zero_run` | `\bS(\d{2,4})$` | `dotnet_repeat_unicode_anchored_004` | `95c175eaeae61b69` | Open |
| 945 | 2.57× | 164,040 | 63,806 | `literal_dense` | `(?i)(^\|[^A-Za-z])liza($\|[^A-Za-z0-9])\|liza-mas/liza` | `go_alternation_unicode_anchored_004` | `4687097e646292b1` | Open |
| 946 | 2.57× | 164,035 | 63,826 | `literal_dense` | `([a-fA-F0-9]{9,}\|([^\/])+\.([^\/]){2,}\|((n\|k\|u\|L\|t\|S)[a-zA-Z0-9]{5,}(CNTRL\|Djz1H\|LV5CY\|mxgaY\|jNy1b))\|(([^\/])+\@passkey))` | `go_alternation_unicode_000` | `36f82b26127026e4` | Open |
| 947 | 2.57× | 163,903 | 63,806 | `newline_run` | `"(?:[^"\\]\|\\.)*"\|'[^']*'\|[^'"\s]\S*[^'"\s]?` | `go_alternation_unicode_002` | `b59c2c3963a7f74c` | Open |
| 948 | 2.57× | 163,903 | 63,806 | `space_run` | `"(?:[^"\\]\|\\.)*"\|'[^']*'\|[^'"\s]\S*[^'"\s]?` | `go_alternation_unicode_002` | `b59c2c3963a7f74c` | Open |
| 949 | 2.57× | 163,902 | 63,806 | `newline_run` | `([^"'>/=\s\p{Cc}]+)(?:\s*=\s*(?:"(.*?)"\|'(.*?)'\|([^'">\s]+)))?` | `dotnet_nested_repeat_unicode_000` | `70fcb6d9a48ad431` | Open |
| 950 | 2.57× | 1,233 | 480 | `pattern_text` | `[\\/](?:artifacts[\\/]Debug\|src)[\\/](?:Az\.)?(?<ModuleName>[a-zA-Z0-9]+)[\\/]` | `dotnet_alternation_ascii_000` | `9716fa0dfdde5c0f` | Open |
| 951 | 2.57× | 163,903 | 63,810 | `space_run` | `^\s*([\w\.\-_]+)\s*[=:]\s*(.*?)\s*([#;].*)?$` | `dotnet_nested_repeat_unicode_anchored_001` | `aedb8c9130cbaa8d` | Open |
| 952 | 2.57× | 1,423 | 554 | `pattern_text` | `(?i)([ex]([0-9]{2})(?:[^0-9]\|$))` | `go_alternation_unicode_anchored_000` | `46ffbbab00787e41` | Open |
| 953 | 2.57× | 163,899 | 63,810 | `newline_run` | `^\s*([\w\.\-_]+)\s*[=:]\s*(.*?)\s*([#;].*)?$` | `dotnet_nested_repeat_unicode_anchored_001` | `aedb8c9130cbaa8d` | Open |
| 954 | 2.57× | 163,894 | 63,810 | `zero_run` | `` ^[^`].*?[`]+.*?[^`]$\|^[`].*[`]+.*[`]$\|^[`]+.*[^`]$\|^[^`].*[`]+$ `` | `go_alternation_unicode_anchored_002` | `982abe3ced31a469` | Open |
| 955 | 2.57× | 163,895 | 63,811 | `zero_run` | `^(?<preLabel>(?:0\|[1-9]\d*\|\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\.(?:0\|[1-9]\d*\|\d*[a-zA-Z-][0-9a-zA-Z-]*))*)?(?:\+(?<buildLabel>[0-9a-zA-Z-]+(?:\.[0-9a-zA-Z-]+)*))?$` | `dotnet_nested_repeat_unicode_anchored_001` | `45c7a0564adf6911` | Open |
| 956 | 2.57× | 163,994 | 63,860 | `literal_sparse` | `` ^[^`].*?[`]+.*?[^`]$\|^[`].*[`]+.*[`]$\|^[`]+.*[^`]$\|^[^`].*[`]+$ `` | `go_alternation_unicode_anchored_002` | `982abe3ced31a469` | Open |
| 957 | 2.57× | 163,854 | 63,830 | `literal_dense` | `` ^[^`].*?[`]+.*?[^`]$\|^[`].*[`]+.*[`]$\|^[`]+.*[^`]$\|^[^`].*[`]+$ `` | `go_alternation_unicode_anchored_002` | `982abe3ced31a469` | Open |
| 958 | 2.56× | 163,996 | 64,036 | `literal_dense` | `(\- )?(Tem.\|Temp.\|Temporada)\s+?\d+?` | `dotnet_alternation_unicode_000` | `d14e1a2efa6a60c1` | Open |
| 959 | 2.56× | 2,639 | 1,031 | `pattern_text` | `(.*?)/providers/microsoft.apimanagement/service/(?<serviceName>[^/]+)/users/(?<userId>[^/]+)` | `dotnet_repeat_unicode_001` | `2390e67bea983611` | Open |
| 960 | 2.56× | 2,279 | 891 | `ascii_prose` | `^(?<title>.+?)[-_. ]+(?<airday>[1-2]\d\|3[01]\|[1-9])(?:th\|st\|rd)[-_. ](?<shortairmonth>jan\|feb\|mar\|apr\|may\|jun\|jul\|aug\|sep\|oct\|nov\|dec)[-_. ](?<airyear>19[4-9]\d` … | `dotnet_alternation_unicode_anchored_000` | `67f606e18f5e1d83` | Open |
| 961 | 2.56× | 1,974 | 772 | `pattern_text` | `  ([A-Z0-9]+-form\|Byte\|Word\|Doubleword\|Halfword)($\| \[) ` | `go_alternation_ascii_anchored_001` | `56d09446773d5924` | Open |
| 962 | 2.56× | 81,974 | 32,066 | `a_run_4096` | `` ^[^`].*?[`]+.*?[^`]$\|^[`].*[`]+.*[`]$\|^[`]+.*[^`]$\|^[^`].*[`]+$ `` | `go_alternation_unicode_anchored_002` | `982abe3ced31a469` | Open |
| 963 | 2.55× | 2,271 | 891 | `ascii_prose` | `^(\s*(?<file>.*)?\((?<line>\d*)(,(?<column>\d*))?\)\s+)?:\s*(?<level>Error\|Warning)?\s*(?<number>.*):\s(?<message>.*)` | `dotnet_nested_repeat_unicode_anchored_001` | `7474686bebff1404` | Open |
| 964 | 2.54× | 163,996 | 64,479 | `literal_sparse` | `` (?m)(?:[ @("`]\|^) `` | `go_alternation_ascii_anchored_001` | `b7f90570c6866fd2` | Open |
| 965 | 2.54× | 163,856 | 64,424 | `literal_dense` | `` (?m)(?:[ @("`]\|^) `` | `go_alternation_ascii_anchored_001` | `b7f90570c6866fd2` | Open |
| 966 | 2.54× | 334,384 | 131,693 | `literal_dense` | `(ttl\|hlim)=(\d+)` | `go_alternation_unicode_000` | `1dad0241bc6bd229` | Open |
| 967 | 2.54× | 918 | 362 | `literal_dense` | `-$` | `go_assertion_ascii_anchored_001` | `07d01e07b497f174` | Open |
| 968 | 2.54× | 918 | 362 | `literal_sparse` | `-$` | `go_assertion_ascii_anchored_001` | `07d01e07b497f174` | Open |
| 969 | 2.54× | 918 | 362 | `newline_run` | `-$` | `go_assertion_ascii_anchored_001` | `07d01e07b497f174` | Open |
| 970 | 2.54× | 918 | 362 | `zero_run` | `-$` | `go_assertion_ascii_anchored_001` | `07d01e07b497f174` | Open |
| 971 | 2.53× | 164,030 | 64,865 | `literal_dense` | `\s*nameserver\s+(?<address>.*)` | `dotnet_repeat_unicode_002` | `1737555df0523ad8` | Open |
| 972 | 2.53× | 3,095 | 1,224 | `ascii_prose` | `^[^.]+\.[^.]+$` | `dotnet_repeat_unicode_anchored_001` | `413eb267b49482c7` | Open |
| 973 | 2.53× | 1,768 | 700 | `pattern_text` | `Сезон\s*[:]*\s+(\d+).+(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)\s*из\s*([\w?])` | `dotnet_nested_repeat_unicode_001` | `8c8d576c1ff30fe7` | Open |
| 974 | 2.52× | 912 | 362 | `space_run` | `-$` | `go_assertion_ascii_anchored_001` | `07d01e07b497f174` | Open |
| 975 | 2.52× | 990 | 393 | `pattern_text` | `/\*!\s*bundlerFriendlyImports\s*\*/` | `dotnet_repeat_unicode_005` | `ccccfa7a524bc409` | Open |
| 976 | 2.52× | 2,249 | 893 | `ascii_prose` | `^(The\|An\|A) (.*?)((?: *\([^)]+\))*)$` | `dotnet_nested_repeat_unicode_anchored_000` | `0bd444ad7cc3a0ef` | Open |
| 977 | 2.51× | 81,976 | 32,712 | `a_run_4096` | `` (?m)(?:[ @("`]\|^) `` | `go_alternation_ascii_anchored_001` | `b7f90570c6866fd2` | Open |
| 978 | 2.51× | 3,635 | 1,451 | `a_run_4096` | `quarantine_non_executables_on_write requires quarantine_and_security_center_registration` | `go_literal_ascii_001` | `d7253664f3f3fbf6` | Open |
| 979 | 2.50× | 372,535 | 149,106 | `ascii_prose` | `(,?[_ ]+(?:or\|and)[_ ]+)\|(,[ ]*)` | `go_alternation_ascii_000` | `2371a65b07d3ebbe` | Open |
| 980 | 2.49× | 1,744 | 700 | `pattern_text` | `Сезон\s*[:]*\s+(\d+).+(?:Серії\|Серія\|Серій\|Епізоди?)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `e17fc4d34930efa6` | Open |
| 981 | 2.49× | 5,700 | 2,292 | `a_run_256` | `^.*?\/\s*` | `dotnet_repeat_unicode_anchored_001` | `86703ca61ff36b48` | Open |
| 982 | 2.48× | 948 | 382 | `literal_dense` | `\.txt$` | `go_assertion_ascii_anchored_001` | `1150bf87a360f05b` | Open |
| 983 | 2.48× | 3,597 | 1,451 | `a_run_4096` | `was not provisioned using batch mode, and cannot be read by this data source` | `go_literal_ascii_001` | `ebde7262843f23e1` | Open |
| 984 | 2.48× | 939 | 379 | `literal_dense` | `_errors$\|_read$\|_read_req$\|_write$\|_write_req$` | `go_alternation_ascii_anchored_001` | `d1f1210c0cc965e9` | Open |
| 985 | 2.48× | 3,644 | 1,472 | `unicode_prose` | `^[^.]+\.[^.]+$` | `dotnet_repeat_unicode_anchored_001` | `413eb267b49482c7` | Open |
| 986 | 2.47× | 2,219 | 898 | `unicode_prose` | `^[^.]+\.dkr[.-]ecr(?:-fips)?\.([^.]+)\.(?:amazonaws\.com(?:\.cn)?\|sc2s\.sgov\.gov\|c2s\.ic\.gov\|on\.aws)$` | `go_alternation_unicode_anchored_001` | `3490a27f4de82d3a` | Open |
| 987 | 2.46× | 2,106 | 856 | `pattern_text` | `(\:(owner\|repo\|branch)\b\|\{[a-z]+\})` | `go_alternation_ascii_anchored_000` | `dded5aeb9573ca1b` | Open |
| 988 | 2.46× | 6,591,422 | 2,683,199 | `alternating` | `[a-zA-Z]+\|[0-9]+` | `go_alternation_ascii_000` | `bf7592e45893108f` | Open |
| 989 | 2.45× | 17,210 | 7,013 | `a_run_65536` | `(?i)<(script\|/script\|!--)` | `go_alternation_unicode_001` | `8651c3f0c0582f79` | Open |
| 990 | 2.45× | 1,245,266 | 508,226 | `a_run_65536` | `^\s*([\w\.\-_]+)\s*[=:]\s*(.*?)\s*([#;].*)?$` | `dotnet_nested_repeat_unicode_anchored_001` | `aedb8c9130cbaa8d` | Open |
| 991 | 2.45× | 1,245,261 | 508,226 | `a_run_65536` | `^az\.[a-z]+$\|^[a-z]+-[a-z\d]+$` | `dotnet_alternation_unicode_anchored_001` | `a29fb28969a8b8b8` | Open |
| 992 | 2.45× | 1,245,244 | 508,226 | `a_run_65536` | `^([^/]+/[^/]+\|(The Go Pro\|Font Awesome ).+\|Build \{\{.+\}\}\|Copyright .+ the Syncthing Authors\.)$` | `go_alternation_unicode_anchored_000` | `9c133946eaa52820` | Open |
| 993 | 2.45× | 1,245,243 | 508,226 | `a_run_65536` | `^(?:(?:WARNING\|ERROR): )?(?<file>.+?)\((?<line>\d+)\,(?<col>\d+)\) : (?<kind>Warning\|Error) (?<code>[^:]+?): (?<message>.+)$` | `dotnet_alternation_unicode_anchored_001` | `c112977ae811c804` | Open |
| 994 | 2.45× | 1,245,232 | 508,222 | `a_run_65536` | `` ["\s!#$%&'()*,./:;<=>?@\[\]\\^`’{}\|~-](?<followingLetter>\w)? `` | `dotnet_repeat_unicode_002` | `3288330c59c07f6a` | Open |
| 995 | 2.45× | 370,496 | 151,213 | `unicode_prose` | `^(?<scheme>.*://)?(?<host>[^:]*)(?<port>:[0-9]{1,5})?$` | `dotnet_nested_repeat_unicode_anchored_001` | `86ee4509da39a24f` | Open |
| 996 | 2.45× | 1,245,238 | 508,333 | `a_run_65536` | `^((?<scheme>[^:/?#]+):)?(//(?<authority>[^/?#]*))?(?<path>[^?#]*)(\?(?<query>[^#]*))?(#(?<fragment>.*))?$` | `dotnet_nested_repeat_unicode_anchored_001` | `ef8a8737c5a36ca8` | Open |
| 997 | 2.45× | 1,245,237 | 508,333 | `a_run_65536` | `^(?<scheme>.*://)?(?<host>[^:]*)(?<port>:[0-9]{1,5})?$` | `dotnet_nested_repeat_unicode_anchored_001` | `86ee4509da39a24f` | Open |
| 998 | 2.45× | 544,862 | 222,528 | `alternating` | `^((?<file>.*)\((?<line>\d*)(,(?<column>\d*))?\)\s){0,}(?<level>\w+)\sCS(?<number>\d*):\s(?<message>.*)` | `dotnet_nested_repeat_unicode_anchored_001` | `18af00904fa95a4a` | Open |
| 999 | 2.45× | 544,828 | 222,530 | `alternating` | `^([^/]+/[^/]+\|(The Go Pro\|Font Awesome ).+\|Build \{\{.+\}\}\|Copyright .+ the Syncthing Authors\.)$` | `go_alternation_unicode_anchored_000` | `9c133946eaa52820` | Open |
| 1000 | 2.45× | 544,827 | 222,530 | `alternating` | `^(?:(?:WARNING\|ERROR): )?(?<file>.+?)\((?<line>\d+)\,(?<col>\d+)\) : (?<kind>Warning\|Error) (?<code>[^:]+?): (?<message>.+)$` | `dotnet_alternation_unicode_anchored_001` | `c112977ae811c804` | Open |
| 1001 | 2.45× | 365,349 | 149,229 | `ascii_prose` | `^(?<scheme>.*://)?(?<host>[^:]*)(?<port>:[0-9]{1,5})?$` | `dotnet_nested_repeat_unicode_anchored_001` | `86ee4509da39a24f` | Open |
| 1002 | 2.45× | 544,822 | 222,637 | `alternating` | `^((?<scheme>[^:/?#]+):)?(//(?<authority>[^/?#]*))?(?<path>[^?#]*)(\?(?<query>[^#]*))?(#(?<fragment>.*))?$` | `dotnet_nested_repeat_unicode_anchored_001` | `ef8a8737c5a36ca8` | Open |
| 1003 | 2.45× | 1,615 | 660 | `a_run_256` | `(?i)mutually exclusive\|conflicting` | `go_alternation_unicode_002` | `107bcd072cc92f93` | Open |
| 1004 | 2.45× | 369,742 | 151,106 | `unicode_prose` | `^([^/]+/[^/]+\|(The Go Pro\|Font Awesome ).+\|Build \{\{.+\}\}\|Copyright .+ the Syncthing Authors\.)$` | `go_alternation_unicode_anchored_000` | `9c133946eaa52820` | Open |
| 1005 | 2.45× | 4,070 | 1,664 | `pattern_text` | `(?i)\btomorrow(?:[\s,]+(?:at){0,1}\s*\|[\s,]*\|$)` | `dotnet_alternation_unicode_anchored_001` | `d2b41366e5d5cd5d` | Open |
| 1006 | 2.45× | 369,718 | 151,213 | `unicode_prose` | `^((?<scheme>[^:/?#]+):)?(//(?<authority>[^/?#]*))?(?<path>[^?#]*)(\?(?<query>[^#]*))?(#(?<fragment>.*))?$` | `dotnet_nested_repeat_unicode_anchored_001` | `ef8a8737c5a36ca8` | Open |
| 1007 | 2.44× | 364,854 | 149,229 | `ascii_prose` | `^((?<scheme>[^:/?#]+):)?(//(?<authority>[^/?#]*))?(?<path>[^?#]*)(\?(?<query>[^#]*))?(#(?<fragment>.*))?$` | `dotnet_nested_repeat_unicode_anchored_001` | `ef8a8737c5a36ca8` | Open |
| 1008 | 2.44× | 1,106 | 453 | `pattern_text` | `[ ]+(?:AKA\|\/)[ ]+` | `dotnet_alternation_ascii_000` | `c02551fe89aa4ab9` | Open |
| 1009 | 2.44× | 155,726 | 63,810 | `zero_run` | `^((?:0\|[1-9]\d*\|\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\.(?:0\|[1-9]\d*\|\d*[a-zA-Z-][0-9a-zA-Z-]*))*)$` | `dotnet_nested_repeat_unicode_anchored_000` | `445bb2020e30a5aa` | Open |
| 1010 | 2.44× | 155,725 | 63,810 | `literal_dense` | `^az\.[a-z]+$\|^[a-z]+-[a-z\d]+$` | `dotnet_alternation_unicode_anchored_001` | `a29fb28969a8b8b8` | Open |
| 1011 | 2.44× | 155,725 | 63,810 | `zero_run` | `^\s*([\w\.\-_]+)\s*[=:]\s*(.*?)\s*([#;].*)?$` | `dotnet_nested_repeat_unicode_anchored_001` | `aedb8c9130cbaa8d` | Open |
| 1012 | 2.44× | 155,709 | 63,808 | `space_run` | `^((?<file>.*)\((?<line>\d*)(,(?<column>\d*))?\)\s){0,}(?<level>\w+)\sCS(?<number>\d*):\s(?<message>.*)` | `dotnet_nested_repeat_unicode_anchored_001` | `18af00904fa95a4a` | Open |
| 1013 | 2.44× | 155,706 | 63,808 | `newline_run` | `^(\s*(?<file>.*)?\((?<line>\d*)(,(?<column>\d*))?\)\s+)?:\s*(?<level>Error\|Warning)?\s*(?<number>.*):\s(?<message>.*)` | `dotnet_nested_repeat_unicode_anchored_001` | `7474686bebff1404` | Open |
| 1014 | 2.44× | 155,706 | 63,808 | `space_run` | `^(\s*(?<file>.*)?\((?<line>\d*)(,(?<column>\d*))?\)\s+)?:\s*(?<level>Error\|Warning)?\s*(?<number>.*):\s(?<message>.*)` | `dotnet_nested_repeat_unicode_anchored_001` | `7474686bebff1404` | Open |
| 1015 | 2.44× | 155,708 | 63,810 | `newline_run` | `^([^/]+/[^/]+\|(The Go Pro\|Font Awesome ).+\|Build \{\{.+\}\}\|Copyright .+ the Syncthing Authors\.)$` | `go_alternation_unicode_anchored_000` | `9c133946eaa52820` | Open |
| 1016 | 2.44× | 155,708 | 63,810 | `space_run` | `^([^/]+/[^/]+\|(The Go Pro\|Font Awesome ).+\|Build \{\{.+\}\}\|Copyright .+ the Syncthing Authors\.)$` | `go_alternation_unicode_anchored_000` | `9c133946eaa52820` | Open |
| 1017 | 2.44× | 155,708 | 63,810 | `zero_run` | `^([^/]+/[^/]+\|(The Go Pro\|Font Awesome ).+\|Build \{\{.+\}\}\|Copyright .+ the Syncthing Authors\.)$` | `go_alternation_unicode_anchored_000` | `9c133946eaa52820` | Open |
| 1018 | 2.44× | 155,707 | 63,810 | `space_run` | `^(?:(?:WARNING\|ERROR): )?(?<file>.+?)\((?<line>\d+)\,(?<col>\d+)\) : (?<kind>Warning\|Error) (?<code>[^:]+?): (?<message>.+)$` | `dotnet_alternation_unicode_anchored_001` | `c112977ae811c804` | Open |
| 1019 | 2.44× | 155,707 | 63,810 | `zero_run` | `^(?:(?:WARNING\|ERROR): )?(?<file>.+?)\((?<line>\d+)\,(?<col>\d+)\) : (?<kind>Warning\|Error) (?<code>[^:]+?): (?<message>.+)$` | `dotnet_alternation_unicode_anchored_001` | `c112977ae811c804` | Open |
| 1020 | 2.44× | 155,696 | 63,806 | `zero_run` | `` ["\s!#$%&'()*,./:;<=>?@\[\]\\^`’{}\|~-](?<followingLetter>\w)? `` | `dotnet_repeat_unicode_002` | `3288330c59c07f6a` | Open |
| 1021 | 2.44× | 155,825 | 63,860 | `literal_sparse` | `^\s*([\w\.\-_]+)\s*[=:]\s*(.*?)\s*([#;].*)?$` | `dotnet_nested_repeat_unicode_anchored_001` | `aedb8c9130cbaa8d` | Open |
| 1022 | 2.44× | 155,812 | 63,862 | `zero_run` | `^(>=\|<=\|>\|<\|==\|!=\|=)?\s*([0-9]+[0-9a-zA-Z.\-+~:_^]*)$` | `go_alternation_unicode_anchored_001` | `a3bccf98789a8e6a` | Open |
| 1023 | 2.44× | 155,879 | 63,891 | `literal_sparse` | `^([^/]+/[^/]+\|(The Go Pro\|Font Awesome ).+\|Build \{\{.+\}\}\|Copyright .+ the Syncthing Authors\.)$` | `go_alternation_unicode_anchored_000` | `9c133946eaa52820` | Open |
| 1024 | 2.44× | 155,795 | 63,862 | `space_run` | `^(?<name>.+?)(\sv(?<volume>[0-9]+))?(\sc(?<chapter>[0-9]+))?$` | `dotnet_nested_repeat_unicode_anchored_000` | `bf80febf560deb08` | Open |
| 1025 | 2.44× | 155,692 | 63,830 | `literal_dense` | `^\s*([\w\.\-_]+)\s*[=:]\s*(.*?)\s*([#;].*)?$` | `dotnet_nested_repeat_unicode_anchored_001` | `aedb8c9130cbaa8d` | Open |
| 1026 | 2.44× | 155,763 | 63,861 | `literal_sparse` | `^az\.[a-z]+$\|^[a-z]+-[a-z\d]+$` | `dotnet_alternation_unicode_anchored_001` | `a29fb28969a8b8b8` | Open |
| 1027 | 2.44× | 155,687 | 63,830 | `literal_dense` | `^((?:include\|exclude)+)\s([\S]+)$` | `go_alternation_unicode_anchored_000` | `2cd76fc8df5d9f1d` | Open |
| 1028 | 2.44× | 155,670 | 63,830 | `literal_dense` | `^([^/]+/[^/]+\|(The Go Pro\|Font Awesome ).+\|Build \{\{.+\}\}\|Copyright .+ the Syncthing Authors\.)$` | `go_alternation_unicode_anchored_000` | `9c133946eaa52820` | Open |
| 1029 | 2.44× | 155,669 | 63,830 | `literal_dense` | `^(?:(?:WARNING\|ERROR): )?(?<file>.+?)\((?<line>\d+)\,(?<col>\d+)\) : (?<kind>Warning\|Error) (?<code>[^:]+?): (?<message>.+)$` | `dotnet_alternation_unicode_anchored_001` | `c112977ae811c804` | Open |
| 1030 | 2.44× | 155,658 | 63,826 | `literal_dense` | `` ["\s!#$%&'()*,./:;<=>?@\[\]\\^`’{}\|~-](?<followingLetter>\w)? `` | `dotnet_repeat_unicode_002` | `3288330c59c07f6a` | Open |
| 1031 | 2.44× | 155,742 | 63,862 | `zero_run` | `^(?<Version>\d+(\s*\.\s*\d+){0,3})(?<Release>-[a-z][0-9a-z-]*)?$` | `dotnet_nested_repeat_unicode_anchored_000` | `c5a3063e9eeedcf9` | Open |
| 1032 | 2.44× | 155,720 | 63,862 | `newline_run` | `^\{\.?([^{}]+)\}$\|^\.?([^{}]+)$` | `go_alternation_unicode_anchored_002` | `add9a269b274b9a3` | Open |
| 1033 | 2.44× | 155,720 | 63,862 | `space_run` | `^\{\.?([^{}]+)\}$\|^\.?([^{}]+)$` | `go_alternation_unicode_anchored_002` | `add9a269b274b9a3` | Open |
| 1034 | 2.44× | 155,840 | 63,924 | `literal_sparse` | `^(?:(?:WARNING\|ERROR): )?(?<file>.+?)\((?<line>\d+)\,(?<col>\d+)\) : (?<kind>Warning\|Error) (?<code>[^:]+?): (?<message>.+)$` | `dotnet_alternation_unicode_anchored_001` | `c112977ae811c804` | Open |
| 1035 | 2.44× | 155,981 | 63,982 | `literal_sparse` | `` ["\s!#$%&'()*,./:;<=>?@\[\]\\^`’{}\|~-](?<followingLetter>\w)? `` | `dotnet_repeat_unicode_002` | `3288330c59c07f6a` | Open |
| 1036 | 2.44× | 53,583 | 21,981 | `ascii_prose` | `(length\|capacity) [0-9]+` | `go_alternation_ascii_000` | `95ac1f1d296f66f9` | Open |
| 1037 | 2.44× | 155,676 | 63,882 | `literal_dense` | `^(?i)((UN)?LICEN(S\|C)E\|COPYING\|README\|NOTICE).*$` | `go_alternation_unicode_anchored_001` | `003cf62411402e6a` | Open |
| 1038 | 2.44× | 155,676 | 63,882 | `literal_dense` | `^(?i)((UN)?LICEN(S\|C)E\|COPYING).*$` | `go_alternation_unicode_anchored_001` | `63b64efda80f54c0` | Open |
| 1039 | 2.44× | 155,702 | 63,917 | `newline_run` | `^((?<scheme>[^:/?#]+):)?(//(?<authority>[^/?#]*))?(?<path>[^?#]*)(\?(?<query>[^#]*))?(#(?<fragment>.*))?$` | `dotnet_nested_repeat_unicode_anchored_001` | `ef8a8737c5a36ca8` | Open |
| 1040 | 2.44× | 155,702 | 63,917 | `space_run` | `^((?<scheme>[^:/?#]+):)?(//(?<authority>[^/?#]*))?(?<path>[^?#]*)(\?(?<query>[^#]*))?(#(?<fragment>.*))?$` | `dotnet_nested_repeat_unicode_anchored_001` | `ef8a8737c5a36ca8` | Open |
| 1041 | 2.44× | 155,702 | 63,917 | `zero_run` | `^((?<scheme>[^:/?#]+):)?(//(?<authority>[^/?#]*))?(?<path>[^?#]*)(\?(?<query>[^#]*))?(#(?<fragment>.*))?$` | `dotnet_nested_repeat_unicode_anchored_001` | `ef8a8737c5a36ca8` | Open |
| 1042 | 2.44× | 155,701 | 63,917 | `newline_run` | `^(?<scheme>.*://)?(?<host>[^:]*)(?<port>:[0-9]{1,5})?$` | `dotnet_nested_repeat_unicode_anchored_001` | `86ee4509da39a24f` | Open |
| 1043 | 2.44× | 155,701 | 63,917 | `zero_run` | `^(?<scheme>.*://)?(?<host>[^:]*)(?<port>:[0-9]{1,5})?$` | `dotnet_nested_repeat_unicode_anchored_001` | `86ee4509da39a24f` | Open |
| 1044 | 2.44× | 155,873 | 63,998 | `literal_sparse` | `^((?<scheme>[^:/?#]+):)?(//(?<authority>[^/?#]*))?(?<path>[^?#]*)(\?(?<query>[^#]*))?(#(?<fragment>.*))?$` | `dotnet_nested_repeat_unicode_anchored_001` | `ef8a8737c5a36ca8` | Open |
| 1045 | 2.43× | 155,815 | 63,999 | `literal_sparse` | `^(?<scheme>.*://)?(?<host>[^:]*)(?<port>:[0-9]{1,5})?$` | `dotnet_nested_repeat_unicode_anchored_001` | `86ee4509da39a24f` | Open |
| 1046 | 2.43× | 155,664 | 63,937 | `literal_dense` | `^((?<scheme>[^:/?#]+):)?(//(?<authority>[^/?#]*))?(?<path>[^?#]*)(\?(?<query>[^#]*))?(#(?<fragment>.*))?$` | `dotnet_nested_repeat_unicode_anchored_001` | `ef8a8737c5a36ca8` | Open |
| 1047 | 2.43× | 155,663 | 63,937 | `literal_dense` | `^(?<scheme>.*://)?(?<host>[^:]*)(?<port>:[0-9]{1,5})?$` | `dotnet_nested_repeat_unicode_anchored_001` | `86ee4509da39a24f` | Open |
| 1048 | 2.43× | 5,694 | 2,340 | `a_run_256` | `^[a-zA-Z][a-zA-Z0-9_]*(\.[a-zA-Z][a-zA-Z0-9_]*)*$` | `go_nested_repeat_ascii_anchored_000` | `ec0bac65e677e9c6` | Open |
| 1049 | 2.43× | 53,393 | 21,960 | `ascii_prose` | `(0[xX][\da-fA-F]+\|0[bB][0-9]+\|0[oO][0-9]+)` | `dotnet_alternation_unicode_000` | `66f1b6ccd7b96547` | Open |
| 1050 | 2.43× | 1,383 | 569 | `pattern_text` | `(</head\s*>)` | `dotnet_repeat_unicode_000` | `a16670bcdf9f24ec` | Open |
| 1051 | 2.43× | 938 | 386 | `literal_dense` | `_rx$\|_rx_drop$\|_rx_errors$\|_rx_packets$\|_tx$\|_tx_drop$\|_tx_errors$\|_tx_packets$` | `go_alternation_ascii_anchored_001` | `70bf9ed335f6319b` | Open |
| 1052 | 2.43× | 77,906 | 32,066 | `a_run_4096` | `^\s*([\w\.\-_]+)\s*[=:]\s*(.*?)\s*([#;].*)?$` | `dotnet_nested_repeat_unicode_anchored_001` | `aedb8c9130cbaa8d` | Open |
| 1053 | 2.43× | 77,901 | 32,066 | `a_run_4096` | `^az\.[a-z]+$\|^[a-z]+-[a-z\d]+$` | `dotnet_alternation_unicode_anchored_001` | `a29fb28969a8b8b8` | Open |
| 1054 | 2.43× | 77,884 | 32,066 | `a_run_4096` | `^([^/]+/[^/]+\|(The Go Pro\|Font Awesome ).+\|Build \{\{.+\}\}\|Copyright .+ the Syncthing Authors\.)$` | `go_alternation_unicode_anchored_000` | `9c133946eaa52820` | Open |
| 1055 | 2.43× | 77,883 | 32,066 | `a_run_4096` | `^(?:(?:WARNING\|ERROR): )?(?<file>.+?)\((?<line>\d+)\,(?<col>\d+)\) : (?<kind>Warning\|Error) (?<code>[^:]+?): (?<message>.+)$` | `dotnet_alternation_unicode_anchored_001` | `c112977ae811c804` | Open |
| 1056 | 2.43× | 77,872 | 32,062 | `a_run_4096` | `` ["\s!#$%&'()*,./:;<=>?@\[\]\\^`’{}\|~-](?<followingLetter>\w)? `` | `dotnet_repeat_unicode_002` | `3288330c59c07f6a` | Open |
| 1057 | 2.43× | 1,603 | 660 | `a_run_256` | `(ttl\|hlim)=(\d+)` | `go_alternation_unicode_000` | `1dad0241bc6bd229` | Open |
| 1058 | 2.43× | 2,879 | 1,186 | `literal_sparse` | `"/(home\|Users)/(?<secret>[^/"]+?)(/\|$)` | `dotnet_alternation_unicode_anchored_001` | `bdc11831a178d862` | Open |
| 1059 | 2.42× | 77,878 | 32,173 | `a_run_4096` | `^((?<scheme>[^:/?#]+):)?(//(?<authority>[^/?#]*))?(?<path>[^?#]*)(\?(?<query>[^#]*))?(#(?<fragment>.*))?$` | `dotnet_nested_repeat_unicode_anchored_001` | `ef8a8737c5a36ca8` | Open |
| 1060 | 2.42× | 77,877 | 32,173 | `a_run_4096` | `^(?<scheme>.*://)?(?<host>[^:]*)(?<port>:[0-9]{1,5})?$` | `dotnet_nested_repeat_unicode_anchored_001` | `86ee4509da39a24f` | Open |
| 1061 | 2.42× | 5,632 | 2,330 | `unicode_prose` | `"/(home\|Users)/(?<secret>[^/"]+?)(/\|$)` | `dotnet_alternation_unicode_anchored_001` | `bdc11831a178d862` | Open |
| 1062 | 2.41× | 1,665 | 690 | `pattern_text` | `golang\.org/x/\|github\.com/syncthing\|^[^.]+(/\|$)` | `go_alternation_unicode_anchored_004` | `9e767f3159a168c2` | Open |
| 1063 | 2.41× | 2,880 | 1,195 | `literal_sparse` | `\x{1B}\[([0-9]+)?m` | `dotnet_nested_repeat_ascii_000` | `489ea64f95fedabb` | Open |
| 1064 | 2.41× | 5,532 | 2,298 | `ascii_prose` | `"/(home\|Users)/(?<secret>[^/"]+?)(/\|$)` | `dotnet_alternation_unicode_anchored_001` | `bdc11831a178d862` | Open |
| 1065 | 2.41× | 18,580 | 7,720 | `a_run_65536` | `(?:^\|, )` | `go_alternation_ascii_anchored_001` | `683cb6a9614e59bb` | Open |
| 1066 | 2.40× | 4,403,945 | 1,831,473 | `alternating` | `[-._]{2,}\|[-._]$` | `go_alternation_ascii_anchored_001` | `5bc9eff5165f2edb` | Open |
| 1067 | 2.40× | 1,054 | 439 | `a_run_256` | `/capitulo-(\d+)(-al-(\d+))?` | `dotnet_nested_repeat_unicode_001` | `69c1fa65f827f205` | Open |
| 1068 | 2.40× | 6,091 | 2,537 | `a_run_256` | `File Size: (.+?)s?$` | `dotnet_repeat_unicode_anchored_004` | `10b5e9f3435a0b05` | Open |
| 1069 | 2.39× | 5,533 | 2,313 | `ascii_prose` | `\x{1B}\[([0-9]+)?m` | `dotnet_nested_repeat_ascii_000` | `489ea64f95fedabb` | Open |
| 1070 | 2.39× | 8,966,496 | 3,748,582 | `alternating` | `[A-Za-z0-9\-_/:\.]*` | `dotnet_repeat_ascii_000` | `9663ab6b3b7d6300` | Open |
| 1071 | 2.39× | 153,300 | 64,095 | `literal_dense` | `\b(?:(?<x264>x264)\|(?<h264>h264)\|(?<xvidhd>XvidHD)\|(?<xvid>Xvid)\|(?<divx>divx))\b` | `dotnet_alternation_ascii_anchored_000` | `0a2ecea4c04dd495` | Open |
| 1072 | 2.39× | 1,776 | 743 | `pattern_text` | `^(?<title>.+?)[-_. ]+?[\(\[]?(?<year>\d{4})[\]\)]?` | `dotnet_repeat_unicode_anchored_000` | `384ad8c434d5fadd` | Open |
| 1073 | 2.39× | 1,599 | 669 | `a_run_256` | `[\(\[\{]REQ(UEST(ED)?)?[\)\]\}]` | `dotnet_nested_repeat_ascii_000` | `3e9da2787baf0bc0` | Open |
| 1074 | 2.39× | 2,538 | 1,062 | `pattern_text` | `(.*?)/providers/microsoft.apimanagement/service/(?<serviceName>[^/]+)/loggers/(?<loggerId>[^/]+)` | `dotnet_repeat_unicode_001` | `308d4bc812443e6b` | Open |
| 1075 | 2.39× | 1,608 | 674 | `pattern_text` | `name="(?<name>[^"]+)"` | `dotnet_repeat_unicode_003` | `0e4ebaa0d8cb8243` | Open |
| 1076 | 2.38× | 3,541 | 1,487 | `unicode_prose` | `^(.*\s.*?)(\\*)$` | `dotnet_repeat_unicode_anchored_000` | `d36b0318c3209105` | Open |
| 1077 | 2.38× | 176,239 | 74,100 | `a_run_65536` | `\b(?:(?<q480p>480p\|640x480\|848x480)\|(?<q576p>576p)\|(?<q720p>720p\|1280x720)\|(?<q1080p>1080p\|1920x1080))\b` | `dotnet_alternation_ascii_anchored_000` | `98c1e5fcf9d4c030` | Open |
| 1078 | 2.37× | 788 | 332 | `pattern_text` | `\b((?:19\|20)\d{2})$` | `dotnet_alternation_unicode_anchored_001` | `ef8e2ac3db8a4b8a` | Open |
| 1079 | 2.37× | 951 | 402 | `literal_dense` | `\bThe Movie$` | `dotnet_assertion_ascii_anchored_000` | `f9495bae40fa3a12` | Open |
| 1080 | 2.36× | 757,970 | 320,690 | `ascii_prose` | `\b(go (test\|build\|vet\|run\|mod\|get\|install\|generate\|work\|clean)\|brew (install\|upgrade\|uninstall\|reinstall\|tap)\|golangci-lint\|gofmt\|pytest\|python3? -m\|uv (run\|pip` … | `go_alternation_ascii_anchored_001` | `9d2b9d5fe029d5e2` | Open |
| 1081 | 2.36× | 1,426 | 604 | `pattern_text` | `\["[a-z._]*(username\|password)",\d,"(?<secret>[^"]+?)"` | `dotnet_alternation_unicode_000` | `7b2f53b05de91dc9` | Open |
| 1082 | 2.36× | 686,079 | 290,611 | `ascii_prose` | `\b([a-f0-9]+)\b` | `dotnet_repeat_ascii_anchored_001` | `1772fb249470fa29` | Open |
| 1083 | 2.36× | 948 | 402 | `literal_dense` | `(?i)^\s*["']?(name\|displayName\|version\|author)["']?\s*:\s*(.*?)\s*,?\s*$` | `go_alternation_unicode_anchored_001` | `0af0bf33b7f38008` | Open |
| 1084 | 2.36× | 7,706 | 3,269 | `alternating` | `(?i)<(script\|/script\|!--)` | `go_alternation_unicode_001` | `8651c3f0c0582f79` | Open |
| 1085 | 2.35× | 3,417 | 1,451 | `a_run_4096` | `quarantine_non_executables_on_write requires detect_non_executables_on_write` | `go_literal_ascii_000` | `670a9504c70a70a0` | Open |
| 1086 | 2.35× | 2,088 | 887 | `unicode_prose` | `^(.*)%%(.*)%%` | `dotnet_repeat_unicode_anchored_000` | `34a79378b77cb085` | Open |
| 1087 | 2.35× | 2,092 | 889 | `unicode_prose` | `^.*\-(.*)$` | `dotnet_repeat_unicode_anchored_001` | `039713f7da5b3fa3` | Open |
| 1088 | 2.35× | 2,105 | 896 | `unicode_prose` | `^\s*(?<ORIGIN>(?<FILENAME>.*):(?<LOCATION>(?<LINE>[0-9]*):(?<COLUMN>[0-9]*))):(?<CATEGORY> error\| warning):(?<TEXT>.*)` | `dotnet_alternation_unicode_anchored_000` | `191e9e18592cc9fd` | Open |
| 1089 | 2.35× | 2,087 | 889 | `unicode_prose` | `^(.+?)/(.+)$` | `dotnet_repeat_unicode_anchored_000` | `eedcad96777969e5` | Open |
| 1090 | 2.34× | 2,101 | 898 | `unicode_prose` | `^(\d+>)?(?<FILENAME>.*)\((?<LOCATION>[\,,0-9,-]*)\)\s*$` | `dotnet_nested_repeat_unicode_anchored_001` | `34000ac0d9e55131` | Open |
| 1091 | 2.34× | 2,604 | 1,113 | `pattern_text` | `(.*?)/providers/microsoft.apimanagement/service/(?<serviceName>[^/]+)/products/(?<productId>[^/]+)` | `dotnet_repeat_unicode_001` | `c2ae866c8b1212b9` | Open |
| 1092 | 2.34× | 1,303 | 557 | `pattern_text` | `^(?<scheme>[a-zA-Z][a-zA-Z0-9+._\-]+:/{0,2})??[^/\\]*@` | `dotnet_nested_repeat_unicode_anchored_001` | `acaddc61d9c624ea` | Open |
| 1093 | 2.34× | 8,382 | 3,585 | `literal_dense` | `[\+\{\\\[\\|\(\)\.\^\$]` | `dotnet_class_ascii_000` | `431dc96f9e1e3e37` | Open |
| 1094 | 2.34× | 2,094 | 896 | `unicode_prose` | `^(.*) \(#(\d+)\)(?:\n\|$)` | `dotnet_alternation_unicode_anchored_000` | `d92ed61a6075e474` | Open |
| 1095 | 2.34× | 2,094 | 896 | `unicode_prose` | `^(?<title>.+?)[_. ](?<absoluteepisode>\d{1,4})(?:[_. ]+)(?:BLM\|B[oö]l[uü]m)` | `dotnet_alternation_unicode_anchored_000` | `30f6e9ef1918d1fb` | Open |
| 1096 | 2.34× | 2,093 | 896 | `unicode_prose` | `^(.*?url)=(.*?)(?:;\|$)` | `dotnet_alternation_unicode_anchored_000` | `f75a9fc82e37bde6` | Open |
| 1097 | 2.33× | 194,642 | 83,379 | `unicode_prose` | `\b(?:(?:25[0-5]\|2[0-4][0-9]\|[01]?[0-9][0-9]?)\.){3}(?:25[0-5]\|2[0-4][0-9]\|[01]?[0-9][0-9]?)\b` | `dotnet_nested_repeat_ascii_anchored_000` | `b0082435fbd4b2e4` | Open |
| 1098 | 2.33× | 2,406 | 1,031 | `pattern_text` | `([A-UW-Z)])( LICENSE)?\s*[,(-]?\s*(V\|V\.\|VER\|VER\.\|VERSION\|VERSION-\|-)?\s*([1-9](\.\d)*)[)]?` | `go_alternation_unicode_000` | `d84a1d759f5274b3` | Open |
| 1099 | 2.33× | 2,093 | 898 | `unicode_prose` | `^(.*)/transformations/(fpe\|tokenization)/([^/]*)$` | `go_alternation_unicode_anchored_000` | `e88183a6969ce308` | Open |
| 1100 | 2.33× | 2,053 | 881 | `ascii_prose` | `^(.*)%%(.*)%%` | `dotnet_repeat_unicode_anchored_000` | `34a79378b77cb085` | Open |
| 1101 | 2.33× | 2,088 | 898 | `unicode_prose` | ``` ^(?<entity>.+)``(?<typars>\d+)$ ``` | `dotnet_repeat_unicode_anchored_000` | `e4daf9086054c44b` | Open |
| 1102 | 2.33× | 5,686,479 | 2,445,706 | `alternating` | `-?[0-9]+(?:\.[0-9]+)?` | `dotnet_nested_repeat_ascii_000` | `a7731b5c5f001d52` | Open |
| 1103 | 2.33× | 2,053 | 883 | `ascii_prose` | `^.*\-(.*)$` | `dotnet_repeat_unicode_anchored_001` | `039713f7da5b3fa3` | Open |
| 1104 | 2.32× | 2,087 | 898 | `unicode_prose` | `^(.+) \((\d+)\)$` | `dotnet_repeat_unicode_anchored_000` | `aece12476652b378` | Open |
| 1105 | 2.32× | 2,087 | 898 | `unicode_prose` | `^(.*)\[(.*)\](.*)$` | `dotnet_repeat_unicode_anchored_000` | `c89008ab459bfb34` | Open |
| 1106 | 2.32× | 1,179,712 | 508,214 | `a_run_65536` | `^[\/\\\$\%]+$\|^.*[<>].*$` | `dotnet_alternation_unicode_anchored_001` | `e1477baf5c40b5dc` | Open |
| 1107 | 2.32× | 1,179,739 | 508,260 | `a_run_65536` | `\A(?:(0\|[1-9][0-9]*):)?[a-zA-Z0-9.+~]+(?:-[a-zA-Z0-9.+-~]+)?\z` | `go_nested_repeat_ascii_anchored_001` | `edaaf71c3224dc6e` | Open |
| 1108 | 2.32× | 1,179,721 | 508,260 | `a_run_65536` | `^[a-z0-9][a-z0-9_]*(/[a-z0-9][a-z0-9_]*)*$` | `go_nested_repeat_ascii_anchored_000` | `380068e42dce3e09` | Open |
| 1109 | 2.32× | 1,179,689 | 508,260 | `a_run_65536` | `^[a-z0-9]+(-[a-z0-9]+)*$` | `go_nested_repeat_ascii_anchored_000` | `c1e0650c75770e8b` | Open |
| 1110 | 2.32× | 1,179,689 | 508,260 | `a_run_65536` | `^[a-zA-Z0-9]+(-[a-zA-Z0-9]+)*$` | `go_nested_repeat_ascii_anchored_000` | `d61279dc704af0cb` | Open |
| 1111 | 2.32× | 1,179,689 | 508,260 | `a_run_65536` | `^[a-z0-9]+(?:-[a-z0-9]+)*$` | `go_nested_repeat_ascii_anchored_001` | `ab8b0cc4b70ffb78` | Open |
| 1112 | 2.32× | 516,160 | 222,518 | `alternating` | `^[\/\\\$\%]+$\|^.*[<>].*$` | `dotnet_alternation_unicode_anchored_001` | `e1477baf5c40b5dc` | Open |
| 1113 | 2.32× | 1,179,702 | 508,872 | `a_run_65536` | `` (?m)(?:[ \t("`]\|^) `` | `go_alternation_ascii_anchored_001` | `c7e6d604d2e06687` | Open |
| 1114 | 2.32× | 6,764 | 2,918 | `a_run_256` | `\b[\w']*\b` | `dotnet_repeat_unicode_anchored_004` | `a5abedb3ec3b7de3` | Open |
| 1115 | 2.32× | 512,845 | 221,247 | `unicode_prose` | `\p{Pd}+` | `dotnet_repeat_unicode_006` | `46b0384d5ad4c31a` | Open |
| 1116 | 2.31× | 3,377 | 1,460 | `a_run_4096` | `api error NoSuchBucket: The specified bucket does not exist` | `go_literal_ascii_001` | `c9917dd4e8abf849` | Open |
| 1117 | 2.31× | 147,610 | 63,836 | `literal_sparse` | `^[\/\\\$\%]+$\|^.*[<>].*$` | `dotnet_alternation_unicode_anchored_001` | `e1477baf5c40b5dc` | Open |
| 1118 | 2.31× | 147,520 | 63,798 | `space_run` | `^[\/\\\$\%]+$\|^.*[<>].*$` | `dotnet_alternation_unicode_anchored_001` | `e1477baf5c40b5dc` | Open |
| 1119 | 2.31× | 147,520 | 63,798 | `zero_run` | `^[\/\\\$\%]+$\|^.*[<>].*$` | `dotnet_alternation_unicode_anchored_001` | `e1477baf5c40b5dc` | Open |
| 1120 | 2.31× | 147,484 | 63,790 | `literal_dense` | `^[\/\\\$\%]+$\|^.*[<>].*$` | `dotnet_alternation_unicode_anchored_001` | `e1477baf5c40b5dc` | Open |
| 1121 | 2.31× | 62,145 | 26,883 | `a_run_65536` | `[\r\n\t\u0085\u2028\u2029]` | `dotnet_class_unicode_000` | `974e694edb880b78` | Open |
| 1122 | 2.31× | 62,145 | 26,883 | `a_run_65536` | `['.\u0060\u00B4\u2018\u2019]` | `dotnet_class_unicode_000` | `2591593a83f2e323` | Open |
| 1123 | 2.31× | 147,547 | 63,844 | `literal_dense` | `\A(?:(0\|[1-9][0-9]*):)?[a-zA-Z0-9.+~]+(?:-[a-zA-Z0-9.+-~]+)?\z` | `go_nested_repeat_ascii_anchored_001` | `edaaf71c3224dc6e` | Open |
| 1124 | 2.31× | 147,532 | 63,844 | `zero_run` | `\A(?:(0\|[1-9][0-9]*):)?[a-zA-Z0-9.+~]+(?:-[a-zA-Z0-9.+-~]+)?\z` | `go_nested_repeat_ascii_anchored_001` | `edaaf71c3224dc6e` | Open |
| 1125 | 2.31× | 147,583 | 63,867 | `literal_sparse` | `\A(?:(0\|[1-9][0-9]*):)?[a-zA-Z0-9.+~]+(?:-[a-zA-Z0-9.+-~]+)?\z` | `go_nested_repeat_ascii_anchored_001` | `edaaf71c3224dc6e` | Open |
| 1126 | 2.31× | 147,529 | 63,844 | `literal_dense` | `^[a-z0-9][a-z0-9_]*(/[a-z0-9][a-z0-9_]*)*$` | `go_nested_repeat_ascii_anchored_000` | `380068e42dce3e09` | Open |
| 1127 | 2.31× | 147,529 | 63,844 | `zero_run` | `^[a-z0-9][a-z0-9_]*(/[a-z0-9][a-z0-9_]*)*$` | `go_nested_repeat_ascii_anchored_000` | `380068e42dce3e09` | Open |
| 1128 | 2.31× | 147,565 | 63,867 | `literal_sparse` | `^[a-z0-9][a-z0-9_]*(/[a-z0-9][a-z0-9_]*)*$` | `go_nested_repeat_ascii_anchored_000` | `380068e42dce3e09` | Open |
| 1129 | 2.31× | 147,497 | 63,844 | `literal_dense` | `^[a-z0-9]+(-[a-z0-9]+)*$` | `go_nested_repeat_ascii_anchored_000` | `c1e0650c75770e8b` | Open |
| 1130 | 2.31× | 147,497 | 63,844 | `zero_run` | `^[a-z0-9]+(-[a-z0-9]+)*$` | `go_nested_repeat_ascii_anchored_000` | `c1e0650c75770e8b` | Open |
| 1131 | 2.31× | 147,497 | 63,844 | `literal_dense` | `^[a-zA-Z0-9]+(-[a-zA-Z0-9]+)*$` | `go_nested_repeat_ascii_anchored_000` | `d61279dc704af0cb` | Open |
| 1132 | 2.31× | 147,497 | 63,844 | `zero_run` | `^[a-zA-Z0-9]+(-[a-zA-Z0-9]+)*$` | `go_nested_repeat_ascii_anchored_000` | `d61279dc704af0cb` | Open |
| 1133 | 2.31× | 147,497 | 63,844 | `literal_dense` | `^[a-z0-9]+(?:-[a-z0-9]+)*$` | `go_nested_repeat_ascii_anchored_001` | `ab8b0cc4b70ffb78` | Open |
| 1134 | 2.31× | 147,497 | 63,844 | `zero_run` | `^[a-z0-9]+(?:-[a-z0-9]+)*$` | `go_nested_repeat_ascii_anchored_001` | `ab8b0cc4b70ffb78` | Open |
| 1135 | 2.31× | 147,533 | 63,867 | `literal_sparse` | `^[a-z0-9]+(-[a-z0-9]+)*$` | `go_nested_repeat_ascii_anchored_000` | `c1e0650c75770e8b` | Open |
| 1136 | 2.31× | 147,533 | 63,867 | `literal_sparse` | `^[a-zA-Z0-9]+(-[a-zA-Z0-9]+)*$` | `go_nested_repeat_ascii_anchored_000` | `d61279dc704af0cb` | Open |
| 1137 | 2.31× | 147,533 | 63,867 | `literal_sparse` | `^[a-z0-9]+(?:-[a-z0-9]+)*$` | `go_nested_repeat_ascii_anchored_001` | `ab8b0cc4b70ffb78` | Open |
| 1138 | 2.31× | 147,506 | 63,899 | `space_run` | `^[ \t]*(?:(?:>[ \t]*)\|(?:(?:[-+*]\|[0-9]+[.)])[ \t]+))*$` | `go_nested_repeat_ascii_anchored_001` | `ee8744d65cdf3ce6` | Open |
| 1139 | 2.31× | 1,752 | 759 | `empty` | `^\s*\|[\s-]*$` | `dotnet_alternation_unicode_anchored_002` | `42fa38e9243d3f66` | Open |
| 1140 | 2.31× | 22,127 | 9,588 | `newline_run` | `\b(?:(?<q480p>480p\|640x480\|848x480)\|(?<q576p>576p)\|(?<q720p>720p\|1280x720)\|(?<q1080p>1080p\|1920x1080))\b` | `dotnet_alternation_ascii_anchored_000` | `98c1e5fcf9d4c030` | Open |
| 1141 | 2.31× | 22,127 | 9,588 | `space_run` | `\b(?:(?<q480p>480p\|640x480\|848x480)\|(?<q576p>576p)\|(?<q720p>720p\|1280x720)\|(?<q1080p>1080p\|1920x1080))\b` | `dotnet_alternation_ascii_anchored_000` | `98c1e5fcf9d4c030` | Open |
| 1142 | 2.30× | 73,792 | 32,054 | `a_run_4096` | `^[\/\\\$\%]+$\|^.*[<>].*$` | `dotnet_alternation_unicode_anchored_001` | `e1477baf5c40b5dc` | Open |
| 1143 | 2.30× | 73,819 | 32,100 | `a_run_4096` | `\A(?:(0\|[1-9][0-9]*):)?[a-zA-Z0-9.+~]+(?:-[a-zA-Z0-9.+-~]+)?\z` | `go_nested_repeat_ascii_anchored_001` | `edaaf71c3224dc6e` | Open |
| 1144 | 2.30× | 73,801 | 32,100 | `a_run_4096` | `^[a-z0-9][a-z0-9_]*(/[a-z0-9][a-z0-9_]*)*$` | `go_nested_repeat_ascii_anchored_000` | `380068e42dce3e09` | Open |
| 1145 | 2.30× | 2,053 | 893 | `ascii_prose` | ``` ^(?<entity>.+)``(?<typars>\d+)$ ``` | `dotnet_repeat_unicode_anchored_000` | `e4daf9086054c44b` | Open |
| 1146 | 2.30× | 1,016 | 442 | `a_run_256` | `/\*!\s*bundlerFriendlyImports\s*\*/` | `dotnet_repeat_unicode_005` | `ccccfa7a524bc409` | Open |
| 1147 | 2.30× | 2,094 | 911 | `unicode_prose` | `^(?<name>.+?)\s\((?<seriesName>.+?),\s#(?<index>[0-9]+)\)(?:\.0)?((\s\((?<year>[0-9]{4})\))?)$` | `dotnet_nested_repeat_unicode_anchored_000` | `036ec9d9010ed2ac` | Open |
| 1148 | 2.30× | 2,094 | 911 | `unicode_prose` | `^(?<seriesName>.+?)((\s\((?<seriesYear>[0-9]{4})\))?)\s#(?<index>[0-9]+)(?:\.0)?((\s\(of\s(?<count>[0-9]+)\))?)((\s\((?<year>[0-9]{4})\))?)$` | `dotnet_nested_repeat_unicode_anchored_000` | `eb37980fb313de07` | Open |
| 1149 | 2.30× | 73,769 | 32,100 | `a_run_4096` | `^[a-z0-9]+(-[a-z0-9]+)*$` | `go_nested_repeat_ascii_anchored_000` | `c1e0650c75770e8b` | Open |
| 1150 | 2.30× | 73,769 | 32,100 | `a_run_4096` | `^[a-zA-Z0-9]+(-[a-zA-Z0-9]+)*$` | `go_nested_repeat_ascii_anchored_000` | `d61279dc704af0cb` | Open |
| 1151 | 2.30× | 73,769 | 32,100 | `a_run_4096` | `^[a-z0-9]+(?:-[a-z0-9]+)*$` | `go_nested_repeat_ascii_anchored_001` | `ab8b0cc4b70ffb78` | Open |
| 1152 | 2.30× | 2,052 | 893 | `ascii_prose` | `^(.+) \((\d+)\)$` | `dotnet_repeat_unicode_anchored_000` | `aece12476652b378` | Open |
| 1153 | 2.30× | 2,052 | 893 | `ascii_prose` | `^(.*)\[(.*)\](.*)$` | `dotnet_repeat_unicode_anchored_000` | `c89008ab459bfb34` | Open |
| 1154 | 2.30× | 2,047 | 891 | `ascii_prose` | `^(.*) \(#(\d+)\)(?:\n\|$)` | `dotnet_alternation_unicode_anchored_000` | `d92ed61a6075e474` | Open |
| 1155 | 2.30× | 2,047 | 891 | `ascii_prose` | `^(?<title>.+?)[_. ](?<absoluteepisode>\d{1,4})(?:[_. ]+)(?:BLM\|B[oö]l[uü]m)` | `dotnet_alternation_unicode_anchored_000` | `30f6e9ef1918d1fb` | Open |
| 1156 | 2.29× | 2,043 | 891 | `ascii_prose` | `^\s*(?<ORIGIN>(?<FILENAME>.*):(?<LOCATION>(?<LINE>[0-9]*):(?<COLUMN>[0-9]*))):(?<CATEGORY> error\| warning):(?<TEXT>.*)` | `dotnet_alternation_unicode_anchored_000` | `191e9e18592cc9fd` | Open |
| 1157 | 2.29× | 27,297 | 11,907 | `alternating` | `[\r\n\t\u0085\u2028\u2029]` | `dotnet_class_unicode_000` | `974e694edb880b78` | Open |
| 1158 | 2.29× | 27,297 | 11,907 | `alternating` | `['.\u0060\u00B4\u2018\u2019]` | `dotnet_class_unicode_000` | `2591593a83f2e323` | Open |
| 1159 | 2.29× | 2,046 | 893 | `ascii_prose` | `^(\d+>)?(?<FILENAME>.*)\((?<LOCATION>[\,,0-9,-]*)\)\s*$` | `dotnet_nested_repeat_unicode_anchored_001` | `34000ac0d9e55131` | Open |
| 1160 | 2.29× | 50,102 | 21,872 | `ascii_prose` | `Executable doesn't exist\|could not determine executable to run\|\[cloudprober-internal-error\]` | `go_alternation_ascii_000` | `00cabb9a2b4f58f7` | Open |
| 1161 | 2.29× | 147,600 | 64,479 | `literal_sparse` | `` (?m)(?:[ \t("`]\|^) `` | `go_alternation_ascii_anchored_001` | `c7e6d604d2e06687` | Open |
| 1162 | 2.29× | 147,474 | 64,424 | `literal_dense` | `` (?m)(?:[ \t("`]\|^) `` | `go_alternation_ascii_anchored_001` | `c7e6d604d2e06687` | Open |
| 1163 | 2.29× | 1,632 | 713 | `pattern_text` | `^(.*)/transformations/(fpe\|tokenization)/([^/]*)$` | `go_alternation_unicode_anchored_000` | `e88183a6969ce308` | Open |
| 1164 | 2.29× | 147,510 | 64,456 | `zero_run` | `` (?m)(?:[ \t("`]\|^) `` | `go_alternation_ascii_anchored_001` | `c7e6d604d2e06687` | Open |
| 1165 | 2.29× | 1,174 | 513 | `pattern_text` | `<\w+((\s+[^"'>/=\s\p{Cc}]+(\s*=\s*(?:".*?"\|'.*?'\|[^'">\s]+))?)+\s*\|\s*)/?>` | `dotnet_nested_repeat_unicode_001` | `f666e13ade8fd79b` | Open |
| 1166 | 2.29× | 2,732 | 1,195 | `literal_dense` | `(?i)<(script\|/script\|!--)` | `go_alternation_unicode_001` | `8651c3f0c0582f79` | Open |
| 1167 | 2.28× | 2,040 | 893 | `ascii_prose` | `` ^[^`].*?[`]+.*?[^`]$\|^[`].*[`]+.*[`]$\|^[`]+.*[^`]$\|^[^`].*[`]+$ `` | `go_alternation_unicode_anchored_002` | `982abe3ced31a469` | Open |
| 1168 | 2.28× | 2,047 | 898 | `ascii_prose` | `^(?<name>.+?)\s\((?<seriesName>.+?),\s#(?<index>[0-9]+)\)(?:\.0)?((\s\((?<year>[0-9]{4})\))?)$` | `dotnet_nested_repeat_unicode_anchored_000` | `036ec9d9010ed2ac` | Open |
| 1169 | 2.28× | 2,047 | 898 | `ascii_prose` | `^(?<seriesName>.+?)((\s\((?<seriesYear>[0-9]{4})\))?)\s#(?<index>[0-9]+)(?:\.0)?((\s\(of\s(?<count>[0-9]+)\))?)((\s\((?<year>[0-9]{4})\))?)$` | `dotnet_nested_repeat_unicode_anchored_000` | `eb37980fb313de07` | Open |
| 1170 | 2.28× | 5,270 | 2,313 | `ascii_prose` | `(?i)<(script\|/script\|!--)` | `go_alternation_unicode_001` | `8651c3f0c0582f79` | Open |
| 1171 | 2.28× | 2,287 | 1,004 | `pattern_text` | `(?i)\bSIRET\s*[:#]?\s*\d{3}\s?\d{3}\s?\d{3}\s?(?:\d{5}\|\d{3}\s?\d{2})\b` | `go_alternation_unicode_anchored_002` | `3873ff3557462216` | Open |
| 1172 | 2.27× | 38,201 | 16,792 | `unicode_prose` | `(?i)\b((MKV\|AVI\|MP4))\b` | `go_alternation_unicode_anchored_002` | `e23bf601ac7253fb` | Open |
| 1173 | 2.27× | 3,784 | 1,664 | `pattern_text` | `(?i)\btoday(?:[\s,]+(?:at){0,1}\s*\|[\s,]*\|$)` | `dotnet_alternation_unicode_anchored_001` | `3dd347f61fb57bf7` | Open |
| 1174 | 2.27× | 50,340 | 22,160 | `unicode_prose` | `Executable doesn't exist\|could not determine executable to run\|\[cloudprober-internal-error\]` | `go_alternation_ascii_000` | `00cabb9a2b4f58f7` | Open |
| 1175 | 2.27× | 4,631 | 2,043 | `a_run_256` | `\b(go (test\|build\|vet\|run\|mod\|get\|install\|generate\|work\|clean)\|brew (install\|upgrade\|uninstall\|reinstall\|tap)\|golangci-lint\|gofmt\|pytest\|python3? -m\|uv (run\|pip` … | `go_alternation_ascii_anchored_001` | `9d2b9d5fe029d5e2` | Open |
| 1176 | 2.27× | 940 | 415 | `literal_dense` | `^\s*Successfully registered URL "(?<url>[^"]+)" for site.*$` | `dotnet_repeat_unicode_anchored_001` | `d48b9595778f4394` | Open |
| 1177 | 2.26× | 1,694 | 748 | `a_run_256` | `(?i)token\|key\|secret\|password\|cookie\|auth` | `go_alternation_unicode_002` | `6572e78909d740c1` | Open |
| 1178 | 2.26× | 751 | 332 | `pattern_text` | `.Cmdlets.dll$` | `dotnet_class_unicode_anchored_000` | `c193e8aa5293b805` | Open |
| 1179 | 2.26× | 8,100 | 3,585 | `literal_dense` | `['.\u0060\u00B4\u2018\u2019]` | `dotnet_class_unicode_000` | `2591593a83f2e323` | Open |
| 1180 | 2.26× | 3,294 | 1,460 | `a_run_4096` | `new size_in_gib should be greater than the existing one` | `go_literal_ascii_000` | `420f378fe2a2330e` | Open |
| 1181 | 2.26× | 8,088 | 3,585 | `literal_dense` | `[\r\n\t\u0085\u2028\u2029]` | `dotnet_class_unicode_000` | `974e694edb880b78` | Open |
| 1182 | 2.26× | 73,782 | 32,712 | `a_run_4096` | `` (?m)(?:[ \t("`]\|^) `` | `go_alternation_ascii_anchored_001` | `c7e6d604d2e06687` | Open |
| 1183 | 2.25× | 2,660 | 1,180 | `space_run` | `\\.(<letter>\\w)` | `dotnet_class_unicode_000` | `ed501256ff2e2899` | Open |
| 1184 | 2.25× | 310 | 138 | `empty` | `# <Populate start>[\s\S\n\r]*# <Populate end>` | `dotnet_repeat_unicode_005` | `98b85239b6a6c5dc` | Open |
| 1185 | 2.25× | 3,316 | 1,477 | `ascii_prose` | `^(.*\s.*?)(\\*)$` | `dotnet_repeat_unicode_anchored_000` | `d36b0318c3209105` | Open |
| 1186 | 2.24× | 5,174 | 2,306 | `a_run_256` | `` ^[^`].*?[`]+.*?[^`]$\|^[`].*[`]+.*[`]$\|^[`]+.*[^`]$\|^[^`].*[`]+$ `` | `go_alternation_unicode_anchored_002` | `982abe3ced31a469` | Open |
| 1187 | 2.24× | 2,660 | 1,186 | `literal_dense` | `\\.(<letter>\\w)` | `dotnet_class_unicode_000` | `ed501256ff2e2899` | Open |
| 1188 | 2.24× | 2,660 | 1,186 | `literal_sparse` | `\\.(<letter>\\w)` | `dotnet_class_unicode_000` | `ed501256ff2e2899` | Open |
| 1189 | 2.24× | 2,660 | 1,186 | `newline_run` | `\\.(<letter>\\w)` | `dotnet_class_unicode_000` | `ed501256ff2e2899` | Open |
| 1190 | 2.24× | 2,660 | 1,186 | `zero_run` | `\\.(<letter>\\w)` | `dotnet_class_unicode_000` | `ed501256ff2e2899` | Open |
| 1191 | 2.24× | 2,663 | 1,189 | `space_run` | `\b(?:ERR\|ERROR\|ERRCODE)[_-][A-Z0-9_]{2,}\b` | `go_alternation_ascii_anchored_001` | `14596387b2624af9` | Open |
| 1192 | 2.24× | 22,972 | 10,274 | `literal_sparse` | `\b(?:(?<x264>x264)\|(?<h264>h264)\|(?<xvidhd>XvidHD)\|(?<xvid>Xvid)\|(?<divx>divx))\b` | `dotnet_alternation_ascii_anchored_000` | `0a2ecea4c04dd495` | Open |
| 1193 | 2.24× | 165,994 | 74,250 | `a_run_65536` | `HIDRATORRENTS\.ORG\|\[?Erai-raws\]?\|\[?Anime Time\]?\|COMANDO4K\.COM\|COMANDO\.TO\|VEMTORRENT\.COM\|VACATORRENT\.COM` | `dotnet_alternation_ascii_000` | `275c16a2c32de408` | Open |
| 1194 | 2.23× | 11,119 | 4,980 | `a_run_4096` | `\b(?:(?<q480p>480p\|640x480\|848x480)\|(?<q576p>576p)\|(?<q720p>720p\|1280x720)\|(?<q1080p>1080p\|1920x1080))\b` | `dotnet_alternation_ascii_anchored_000` | `98c1e5fcf9d4c030` | Open |
| 1195 | 2.23× | 8,032 | 3,598 | `literal_sparse` | `['.\u0060\u00B4\u2018\u2019]` | `dotnet_class_unicode_000` | `2591593a83f2e323` | Open |
| 1196 | 2.23× | 8,022 | 3,598 | `literal_sparse` | `[\r\n\t\u0085\u2028\u2029]` | `dotnet_class_unicode_000` | `974e694edb880b78` | Open |
| 1197 | 2.23× | 2,663 | 1,195 | `newline_run` | `\b(?:ERR\|ERROR\|ERRCODE)[_-][A-Z0-9_]{2,}\b` | `go_alternation_ascii_anchored_001` | `14596387b2624af9` | Open |
| 1198 | 2.23× | 2,663 | 1,195 | `zero_run` | `\b(?:ERR\|ERROR\|ERRCODE)[_-][A-Z0-9_]{2,}\b` | `go_alternation_ascii_anchored_001` | `14596387b2624af9` | Open |
| 1199 | 2.23× | 72,682 | 32,628 | `alternating` | `HIDRATORRENTS\.ORG\|\[?Erai-raws\]?\|\[?Anime Time\]?\|COMANDO4K\.COM\|COMANDO\.TO\|VEMTORRENT\.COM\|VACATORRENT\.COM` | `dotnet_alternation_ascii_000` | `275c16a2c32de408` | Open |
| 1200 | 2.23× | 22,127 | 9,936 | `zero_run` | `\b(?:(?<q480p>480p\|640x480\|848x480)\|(?<q576p>576p)\|(?<q720p>720p\|1280x720)\|(?<q1080p>1080p\|1920x1080))\b` | `dotnet_alternation_ascii_anchored_000` | `98c1e5fcf9d4c030` | Open |
| 1201 | 2.22× | 2,749 | 1,238 | `pattern_text` | `^(\s*(?<file>.*)?\((?<line>\d*)(,(?<column>\d*))?\)\s+)?:\s*(?<level>Error\|Warning)?\s*(?<number>.*):\s(?<message>.*)` | `dotnet_nested_repeat_unicode_anchored_001` | `7474686bebff1404` | Open |
| 1202 | 2.22× | 3,241 | 1,460 | `a_run_4096` | `An argument named "unexpected_attr" is not expected here` | `go_literal_ascii_000` | `63868ee19035a948` | Open |
| 1203 | 2.22× | 49,354 | 22,260 | `unicode_prose` | `HIDRATORRENTS\.ORG\|\[?Erai-raws\]?\|\[?Anime Time\]?\|COMANDO4K\.COM\|COMANDO\.TO\|VEMTORRENT\.COM\|VACATORRENT\.COM` | `dotnet_alternation_ascii_000` | `275c16a2c32de408` | Open |
| 1204 | 2.22× | 48,706 | 21,972 | `ascii_prose` | `HIDRATORRENTS\.ORG\|\[?Erai-raws\]?\|\[?Anime Time\]?\|COMANDO4K\.COM\|COMANDO\.TO\|VEMTORRENT\.COM\|VACATORRENT\.COM` | `dotnet_alternation_ascii_000` | `275c16a2c32de408` | Open |
| 1205 | 2.21× | 1,550 | 700 | `pattern_text` | `Сезон\s*[:]*\s+(\d+).+(?:Серии\|Эпизод\|Выпуски)+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `489890a0b021431d` | Open |
| 1206 | 2.21× | 3,231 | 1,460 | `a_run_4096` | `` Conflicting `gzip_level` and `compression_codec` `` | `go_literal_ascii_000` | `3d1f2438fbfc0844` | Open |
| 1207 | 2.21× | 7,937 | 3,587 | `space_run` | `[\r\n\t\u0085\u2028\u2029]` | `dotnet_class_unicode_000` | `974e694edb880b78` | Open |
| 1208 | 2.21× | 7,937 | 3,587 | `zero_run` | `[\r\n\t\u0085\u2028\u2029]` | `dotnet_class_unicode_000` | `974e694edb880b78` | Open |
| 1209 | 2.21× | 7,937 | 3,587 | `newline_run` | `['.\u0060\u00B4\u2018\u2019]` | `dotnet_class_unicode_000` | `2591593a83f2e323` | Open |
| 1210 | 2.21× | 7,937 | 3,587 | `space_run` | `['.\u0060\u00B4\u2018\u2019]` | `dotnet_class_unicode_000` | `2591593a83f2e323` | Open |
| 1211 | 2.21× | 7,937 | 3,587 | `zero_run` | `['.\u0060\u00B4\u2018\u2019]` | `dotnet_class_unicode_000` | `2591593a83f2e323` | Open |
| 1212 | 2.21× | 3,224 | 1,460 | `a_run_4096` | `VCL-only attributes not supported on Compute services` | `go_literal_ascii_000` | `18c738d21822c5c7` | Open |
| 1213 | 2.21× | 59,535 | 26,992 | `a_run_65536` | `[0-9]{2}[0-9]+[ip]` | `dotnet_repeat_ascii_000` | `e8b8b31d4f3e7563` | Open |
| 1214 | 2.19× | 1,969 | 898 | `pattern_text` | `\bsign\s*\(` | `dotnet_repeat_unicode_anchored_004` | `8e8801d7ee78c99b` | Open |
| 1215 | 2.19× | 1,114,155 | 508,222 | `a_run_65536` | `(?i)(?:\b(?:analysis\|commentary\|final\|assistant\|user)\s+to\s*=\s*(?:functions\.[a-z0-9_-]+\|[a-z_]+)\|\bto\s*=\s*(?:functions\.[a-z0-9_-]+\|analysis\|commentary\|fin` … | `go_alternation_unicode_anchored_004` | `e5f4e9cbb1af0f8c` | Open |
| 1216 | 2.19× | 1,114,200 | 508,260 | `a_run_65536` | `^[A-Za-z][A-Za-z0-9_./-]*$` | `dotnet_repeat_ascii_anchored_000` | `8f2fc49254fde5c2` | Open |
| 1217 | 2.19× | 1,114,198 | 508,260 | `a_run_65536` | `^[0-9a-zA-Z-_.:/]+$` | `dotnet_repeat_ascii_anchored_000` | `102a7ffc19ad6e5b` | Open |
| 1218 | 2.19× | 1,114,198 | 508,260 | `a_run_65536` | `^[-_a-z0-9.]+$` | `dotnet_repeat_ascii_anchored_000` | `a806b8543031d212` | Open |
| 1219 | 2.19× | 1,114,198 | 508,260 | `a_run_65536` | `^[a-zA-Z0-9\.\-]+$` | `dotnet_repeat_ascii_anchored_000` | `818d3332ce132867` | Open |
| 1220 | 2.19× | 1,114,198 | 508,260 | `a_run_65536` | `^[a-zA-Z0-9\.\-/]+$` | `dotnet_repeat_ascii_anchored_000` | `a3a1c2be15ae8b36` | Open |
| 1221 | 2.19× | 1,114,198 | 508,260 | `a_run_65536` | `^([A-Za-z0-9-_]+)$` | `dotnet_repeat_ascii_anchored_000` | `faa50d11f0f0d1db` | Open |
| 1222 | 2.19× | 1,114,198 | 508,260 | `a_run_65536` | `^[a-zA-Z0-9\.\-\s\+\(\)]+$` | `dotnet_repeat_unicode_anchored_001` | `8d36e1df54d555b2` | Open |
| 1223 | 2.19× | 1,114,197 | 508,260 | `a_run_65536` | `^[\S]+$` | `dotnet_repeat_unicode_anchored_001` | `b4553aa67e910d69` | Open |
| 1224 | 2.19× | 1,114,201 | 508,278 | `a_run_65536` | `^[\p{L}\p{Nl}_][\p{L}\p{Nl}\p{Nd}\p{Pc}\p{Mn}\p{Mc}\p{Cf}_]*(?:\.[\p{L}\p{Nl}_][\p{L}\p{Nl}\p{Nd}\p{Pc}\p{Mn}\p{Mc}\p{Cf}_]*)*$` | `dotnet_nested_repeat_unicode_anchored_001` | `e5b5a27d57911b1f` | Open |
| 1225 | 2.19× | 1,114,200 | 508,278 | `a_run_65536` | `^\w+([.-]\w+)*$` | `dotnet_nested_repeat_unicode_anchored_000` | `7bfa14279a48a46b` | Open |
| 1226 | 2.19× | 1,114,198 | 508,278 | `a_run_65536` | `^[\w\.-]+$` | `dotnet_repeat_unicode_anchored_001` | `2b6bdd8de3d13234` | Open |
| 1227 | 2.19× | 1,114,155 | 508,260 | `a_run_65536` | `^[A-Za-z0-9]+(?:[._-](?:[A-Za-z0-9]+))*$` | `go_nested_repeat_ascii_anchored_000` | `a2682d03d0f02b15` | Open |
| 1228 | 2.19× | 1,114,155 | 508,260 | `a_run_65536` | `^[a-zA-Z0-9]+([-_][a-zA-Z0-9]+)*$` | `go_nested_repeat_ascii_anchored_000` | `df9cb259d3b0a622` | Open |
| 1229 | 2.19× | 1,114,155 | 508,260 | `a_run_65536` | `^([a-zA-Z0-9]+[-_])*[a-zA-Z0-9]+$` | `go_nested_repeat_ascii_anchored_001` | `1b49fb32b1c9fe00` | Open |
| 1230 | 2.18× | 1,527 | 699 | `pattern_text` | `# @missing:\s+([0-9A-F]+)(?:\.\.([0-9A-F]+))?;\s+(\w+)` | `dotnet_nested_repeat_unicode_001` | `2338465d2be9c741` | Open |
| 1231 | 2.18× | 139,342 | 63,798 | `zero_run` | `^v?[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?$` | `go_nested_repeat_ascii_anchored_001` | `85e9900c7d10cf8f` | Open |
| 1232 | 2.18× | 139,328 | 63,806 | `newline_run` | `(?<type>\w+)(\((?<length>\d+)(,(?<scale>\d+))?\))?( (?<qualifier>\w+))?` | `dotnet_nested_repeat_unicode_000` | `c508249e566369be` | Open |
| 1233 | 2.18× | 139,328 | 63,806 | `space_run` | `(?<type>\w+)(\((?<length>\d+)(,(?<scale>\d+))?\))?( (?<qualifier>\w+))?` | `dotnet_nested_repeat_unicode_000` | `c508249e566369be` | Open |
| 1234 | 2.18× | 139,311 | 63,806 | `newline_run` | `(\w+\s\S+)` | `dotnet_repeat_unicode_000` | `7707bfcf58cbe02b` | Open |
| 1235 | 2.18× | 139,311 | 63,806 | `space_run` | `(\w+\s\S+)` | `dotnet_repeat_unicode_000` | `7707bfcf58cbe02b` | Open |
| 1236 | 2.18× | 139,308 | 63,806 | `newline_run` | `(\([\p{IsCyrillic}\W]+\))\|(^[\p{IsCyrillic}\W\d]+\/ )\|([\p{IsCyrillic} \-]+,+)\|([\p{IsCyrillic}]+)` | `dotnet_alternation_unicode_anchored_001` | `1a2f5cbdcc293443` | Open |
| 1237 | 2.18× | 139,308 | 63,806 | `space_run` | `(\([\p{IsCyrillic}\W]+\))\|(^[\p{IsCyrillic}\W\d]+\/ )\|([\p{IsCyrillic} \-]+,+)\|([\p{IsCyrillic}]+)` | `dotnet_alternation_unicode_anchored_001` | `1a2f5cbdcc293443` | Open |
| 1238 | 2.18× | 139,308 | 63,806 | `newline_run` | `(?i)(^\|[^A-Za-z])(["']?)([A-Za-z][A-Za-z0-9_.-]*)(["']?)(\s*[:=]\s*)("[^"]*"\|'[^']*'\|[^\s,;}]+)` | `go_alternation_unicode_anchored_000` | `41528b024642653e` | Open |
| 1239 | 2.18× | 139,308 | 63,806 | `space_run` | `(?i)(^\|[^A-Za-z])(["']?)([A-Za-z][A-Za-z0-9_.-]*)(["']?)(\s*[:=]\s*)("[^"]*"\|'[^']*'\|[^\s,;}]+)` | `go_alternation_unicode_anchored_000` | `41528b024642653e` | Open |
| 1240 | 2.18× | 139,308 | 63,806 | `zero_run` | `(?i)(^\|[^A-Za-z])(["']?)([A-Za-z][A-Za-z0-9_.-]*)(["']?)(\s*[:=]\s*)("[^"]*"\|'[^']*'\|[^\s,;}]+)` | `go_alternation_unicode_anchored_000` | `41528b024642653e` | Open |
| 1241 | 2.18× | 139,307 | 63,806 | `zero_run` | `(?i)(?:\b(?:analysis\|commentary\|final\|assistant\|user)\s+to\s*=\s*(?:functions\.[a-z0-9_-]+\|[a-z_]+)\|\bto\s*=\s*(?:functions\.[a-z0-9_-]+\|analysis\|commentary\|fin` … | `go_alternation_unicode_anchored_004` | `e5f4e9cbb1af0f8c` | Open |
| 1242 | 2.18× | 139,352 | 63,844 | `literal_dense` | `^[A-Za-z][A-Za-z0-9_./-]*$` | `dotnet_repeat_ascii_anchored_000` | `8f2fc49254fde5c2` | Open |
| 1243 | 2.18× | 139,434 | 63,882 | `literal_sparse` | `^[\S]+$` | `dotnet_repeat_unicode_anchored_001` | `b4553aa67e910d69` | Open |
| 1244 | 2.18× | 139,350 | 63,844 | `literal_dense` | `^[0-9a-zA-Z-_.:/]+$` | `dotnet_repeat_ascii_anchored_000` | `102a7ffc19ad6e5b` | Open |
| 1245 | 2.18× | 139,350 | 63,844 | `zero_run` | `^[0-9a-zA-Z-_.:/]+$` | `dotnet_repeat_ascii_anchored_000` | `102a7ffc19ad6e5b` | Open |
| 1246 | 2.18× | 139,350 | 63,844 | `literal_dense` | `^[-_a-z0-9.]+$` | `dotnet_repeat_ascii_anchored_000` | `a806b8543031d212` | Open |
| 1247 | 2.18× | 139,350 | 63,844 | `zero_run` | `^[-_a-z0-9.]+$` | `dotnet_repeat_ascii_anchored_000` | `a806b8543031d212` | Open |
| 1248 | 2.18× | 139,350 | 63,844 | `literal_dense` | `^[a-zA-Z0-9\.\-]+$` | `dotnet_repeat_ascii_anchored_000` | `818d3332ce132867` | Open |
| 1249 | 2.18× | 139,350 | 63,844 | `zero_run` | `^[a-zA-Z0-9\.\-]+$` | `dotnet_repeat_ascii_anchored_000` | `818d3332ce132867` | Open |
| 1250 | 2.18× | 139,350 | 63,844 | `literal_dense` | `^[a-zA-Z0-9\.\-/]+$` | `dotnet_repeat_ascii_anchored_000` | `a3a1c2be15ae8b36` | Open |
| 1251 | 2.18× | 139,350 | 63,844 | `zero_run` | `^[a-zA-Z0-9\.\-/]+$` | `dotnet_repeat_ascii_anchored_000` | `a3a1c2be15ae8b36` | Open |
| 1252 | 2.18× | 139,350 | 63,844 | `literal_dense` | `^([A-Za-z0-9-_]+)$` | `dotnet_repeat_ascii_anchored_000` | `faa50d11f0f0d1db` | Open |
| 1253 | 2.18× | 139,350 | 63,844 | `zero_run` | `^([A-Za-z0-9-_]+)$` | `dotnet_repeat_ascii_anchored_000` | `faa50d11f0f0d1db` | Open |
| 1254 | 2.18× | 139,350 | 63,844 | `literal_dense` | `^[a-zA-Z0-9\.\-\s\+\(\)]+$` | `dotnet_repeat_unicode_anchored_001` | `8d36e1df54d555b2` | Open |
| 1255 | 2.18× | 139,350 | 63,844 | `newline_run` | `^[a-zA-Z0-9\.\-\s\+\(\)]+$` | `dotnet_repeat_unicode_anchored_001` | `8d36e1df54d555b2` | Open |
| 1256 | 2.18× | 139,350 | 63,844 | `space_run` | `^[a-zA-Z0-9\.\-\s\+\(\)]+$` | `dotnet_repeat_unicode_anchored_001` | `8d36e1df54d555b2` | Open |
| 1257 | 2.18× | 139,350 | 63,844 | `zero_run` | `^[a-zA-Z0-9\.\-\s\+\(\)]+$` | `dotnet_repeat_unicode_anchored_001` | `8d36e1df54d555b2` | Open |
| 1258 | 2.18× | 139,349 | 63,844 | `zero_run` | `^[\S]+$` | `dotnet_repeat_unicode_anchored_001` | `b4553aa67e910d69` | Open |
| 1259 | 2.18× | 139,386 | 63,867 | `literal_sparse` | `^[A-Za-z][A-Za-z0-9_./-]*$` | `dotnet_repeat_ascii_anchored_000` | `8f2fc49254fde5c2` | Open |
| 1260 | 2.18× | 139,384 | 63,867 | `literal_sparse` | `^[0-9a-zA-Z-_.:/]+$` | `dotnet_repeat_ascii_anchored_000` | `102a7ffc19ad6e5b` | Open |
| 1261 | 2.18× | 139,384 | 63,867 | `literal_sparse` | `^[-_a-z0-9.]+$` | `dotnet_repeat_ascii_anchored_000` | `a806b8543031d212` | Open |
| 1262 | 2.18× | 139,384 | 63,867 | `literal_sparse` | `^[a-zA-Z0-9\.\-]+$` | `dotnet_repeat_ascii_anchored_000` | `818d3332ce132867` | Open |
| 1263 | 2.18× | 139,384 | 63,867 | `literal_sparse` | `^[a-zA-Z0-9\.\-/]+$` | `dotnet_repeat_ascii_anchored_000` | `a3a1c2be15ae8b36` | Open |
| 1264 | 2.18× | 139,384 | 63,867 | `literal_sparse` | `^([A-Za-z0-9-_]+)$` | `dotnet_repeat_ascii_anchored_000` | `faa50d11f0f0d1db` | Open |
| 1265 | 2.18× | 139,384 | 63,867 | `literal_sparse` | `^[a-zA-Z0-9\.\-\s\+\(\)]+$` | `dotnet_repeat_unicode_anchored_001` | `8d36e1df54d555b2` | Open |
| 1266 | 2.18× | 139,315 | 63,836 | `literal_dense` | `^[\S]+$` | `dotnet_repeat_unicode_anchored_001` | `b4553aa67e910d69` | Open |
| 1267 | 2.18× | 139,353 | 63,862 | `literal_dense` | `^[\p{L}\p{Nl}_][\p{L}\p{Nl}\p{Nd}\p{Pc}\p{Mn}\p{Mc}\p{Cf}_]*(?:\.[\p{L}\p{Nl}_][\p{L}\p{Nl}\p{Nd}\p{Pc}\p{Mn}\p{Mc}\p{Cf}_]*)*$` | `dotnet_nested_repeat_unicode_anchored_001` | `e5b5a27d57911b1f` | Open |
| 1268 | 2.18× | 139,352 | 63,862 | `zero_run` | `^\w+([.-]\w+)*$` | `dotnet_nested_repeat_unicode_anchored_000` | `7bfa14279a48a46b` | Open |
| 1269 | 2.18× | 139,350 | 63,862 | `zero_run` | `^[\w\.-]+$` | `dotnet_repeat_unicode_anchored_001` | `2b6bdd8de3d13234` | Open |
| 1270 | 2.18× | 139,307 | 63,844 | `literal_dense` | `^[A-Za-z0-9]+(?:[._-](?:[A-Za-z0-9]+))*$` | `go_nested_repeat_ascii_anchored_000` | `a2682d03d0f02b15` | Open |
| 1271 | 2.18× | 139,307 | 63,844 | `zero_run` | `^[A-Za-z0-9]+(?:[._-](?:[A-Za-z0-9]+))*$` | `go_nested_repeat_ascii_anchored_000` | `a2682d03d0f02b15` | Open |
| 1272 | 2.18× | 139,307 | 63,844 | `literal_dense` | `^[a-zA-Z0-9]+([-_][a-zA-Z0-9]+)*$` | `go_nested_repeat_ascii_anchored_000` | `df9cb259d3b0a622` | Open |
| 1273 | 2.18× | 139,307 | 63,844 | `zero_run` | `^[a-zA-Z0-9]+([-_][a-zA-Z0-9]+)*$` | `go_nested_repeat_ascii_anchored_000` | `df9cb259d3b0a622` | Open |
| 1274 | 2.18× | 139,307 | 63,844 | `literal_dense` | `^([a-zA-Z0-9]+[-_])*[a-zA-Z0-9]+$` | `go_nested_repeat_ascii_anchored_001` | `1b49fb32b1c9fe00` | Open |
| 1275 | 2.18× | 139,307 | 63,844 | `zero_run` | `^([a-zA-Z0-9]+[-_])*[a-zA-Z0-9]+$` | `go_nested_repeat_ascii_anchored_001` | `1b49fb32b1c9fe00` | Open |
| 1276 | 2.18× | 139,341 | 63,867 | `literal_sparse` | `^[A-Za-z0-9]+(?:[._-](?:[A-Za-z0-9]+))*$` | `go_nested_repeat_ascii_anchored_000` | `a2682d03d0f02b15` | Open |
| 1277 | 2.18× | 139,341 | 63,867 | `literal_sparse` | `^[a-zA-Z0-9]+([-_][a-zA-Z0-9]+)*$` | `go_nested_repeat_ascii_anchored_000` | `df9cb259d3b0a622` | Open |
| 1278 | 2.18× | 139,341 | 63,867 | `literal_sparse` | `^([a-zA-Z0-9]+[-_])*[a-zA-Z0-9]+$` | `go_nested_repeat_ascii_anchored_001` | `1b49fb32b1c9fe00` | Open |
| 1279 | 2.18× | 139,437 | 63,912 | `literal_sparse` | `^\w+([.-]\w+)*$` | `dotnet_nested_repeat_unicode_anchored_000` | `7bfa14279a48a46b` | Open |
| 1280 | 2.18× | 139,435 | 63,912 | `literal_sparse` | `^[\w\.-]+$` | `dotnet_repeat_unicode_anchored_001` | `2b6bdd8de3d13234` | Open |
| 1281 | 2.18× | 139,387 | 63,913 | `literal_sparse` | `^[\p{L}\p{Nl}_][\p{L}\p{Nl}\p{Nd}\p{Pc}\p{Mn}\p{Mc}\p{Cf}_]*(?:\.[\p{L}\p{Nl}_][\p{L}\p{Nl}\p{Nd}\p{Pc}\p{Mn}\p{Mc}\p{Cf}_]*)*$` | `dotnet_nested_repeat_unicode_anchored_001` | `e5b5a27d57911b1f` | Open |
| 1282 | 2.18× | 139,318 | 63,882 | `literal_dense` | `^\w+([.-]\w+)*$` | `dotnet_nested_repeat_unicode_anchored_000` | `7bfa14279a48a46b` | Open |
| 1283 | 2.18× | 139,316 | 63,882 | `literal_dense` | `^[\w\.-]+$` | `dotnet_repeat_unicode_anchored_001` | `2b6bdd8de3d13234` | Open |
| 1284 | 2.18× | 6,250,848 | 2,869,734 | `ascii_prose` | `[A-Za-z0-9\-_/:\.]*` | `dotnet_repeat_ascii_000` | `9663ab6b3b7d6300` | Open |
| 1285 | 2.18× | 36,566 | 16,792 | `unicode_prose` | `-(ci\|dev)` | `dotnet_alternation_ascii_000` | `8022e08fc48b1a16` | Open |
| 1286 | 2.18× | 3,622 | 1,664 | `pattern_text` | `(?i)\byesterday(?:[\s,]+(?:at){0,1}\s*\|[\s,]*\|$)` | `dotnet_alternation_unicode_anchored_001` | `43cf82c3d90a1968` | Open |
| 1287 | 2.17× | 1,087 | 500 | `pattern_text` | `(^\|[^/])<Z[A-Za-z1-9]+>` | `go_alternation_unicode_anchored_000` | `09c027f772affaf7` | Open |
| 1288 | 2.17× | 20,842 | 9,588 | `newline_run` | `HIDRATORRENTS\.ORG\|\[?Erai-raws\]?\|\[?Anime Time\]?\|COMANDO4K\.COM\|COMANDO\.TO\|VEMTORRENT\.COM\|VACATORRENT\.COM` | `dotnet_alternation_ascii_000` | `275c16a2c32de408` | Open |
| 1289 | 2.17× | 20,842 | 9,588 | `space_run` | `HIDRATORRENTS\.ORG\|\[?Erai-raws\]?\|\[?Anime Time\]?\|COMANDO4K\.COM\|COMANDO\.TO\|VEMTORRENT\.COM\|VACATORRENT\.COM` | `dotnet_alternation_ascii_000` | `275c16a2c32de408` | Open |
| 1290 | 2.17× | 20,842 | 9,588 | `zero_run` | `HIDRATORRENTS\.ORG\|\[?Erai-raws\]?\|\[?Anime Time\]?\|COMANDO4K\.COM\|COMANDO\.TO\|VEMTORRENT\.COM\|VACATORRENT\.COM` | `dotnet_alternation_ascii_000` | `275c16a2c32de408` | Open |
| 1291 | 2.17× | 69,675 | 32,062 | `a_run_4096` | `(?i)(?:\b(?:analysis\|commentary\|final\|assistant\|user)\s+to\s*=\s*(?:functions\.[a-z0-9_-]+\|[a-z_]+)\|\bto\s*=\s*(?:functions\.[a-z0-9_-]+\|analysis\|commentary\|fin` … | `go_alternation_unicode_anchored_004` | `e5f4e9cbb1af0f8c` | Open |
| 1292 | 2.17× | 69,720 | 32,100 | `a_run_4096` | `^[A-Za-z][A-Za-z0-9_./-]*$` | `dotnet_repeat_ascii_anchored_000` | `8f2fc49254fde5c2` | Open |
| 1293 | 2.17× | 69,718 | 32,100 | `a_run_4096` | `^[0-9a-zA-Z-_.:/]+$` | `dotnet_repeat_ascii_anchored_000` | `102a7ffc19ad6e5b` | Open |
| 1294 | 2.17× | 69,718 | 32,100 | `a_run_4096` | `^[-_a-z0-9.]+$` | `dotnet_repeat_ascii_anchored_000` | `a806b8543031d212` | Open |
| 1295 | 2.17× | 69,718 | 32,100 | `a_run_4096` | `^[a-zA-Z0-9\.\-]+$` | `dotnet_repeat_ascii_anchored_000` | `818d3332ce132867` | Open |
| 1296 | 2.17× | 69,718 | 32,100 | `a_run_4096` | `^[a-zA-Z0-9\.\-/]+$` | `dotnet_repeat_ascii_anchored_000` | `a3a1c2be15ae8b36` | Open |
| 1297 | 2.17× | 69,718 | 32,100 | `a_run_4096` | `^([A-Za-z0-9-_]+)$` | `dotnet_repeat_ascii_anchored_000` | `faa50d11f0f0d1db` | Open |
| 1298 | 2.17× | 69,718 | 32,100 | `a_run_4096` | `^[a-zA-Z0-9\.\-\s\+\(\)]+$` | `dotnet_repeat_unicode_anchored_001` | `8d36e1df54d555b2` | Open |
| 1299 | 2.17× | 69,717 | 32,100 | `a_run_4096` | `^[\S]+$` | `dotnet_repeat_unicode_anchored_001` | `b4553aa67e910d69` | Open |
| 1300 | 2.17× | 69,721 | 32,118 | `a_run_4096` | `^[\p{L}\p{Nl}_][\p{L}\p{Nl}\p{Nd}\p{Pc}\p{Mn}\p{Mc}\p{Cf}_]*(?:\.[\p{L}\p{Nl}_][\p{L}\p{Nl}\p{Nd}\p{Pc}\p{Mn}\p{Mc}\p{Cf}_]*)*$` | `dotnet_nested_repeat_unicode_anchored_001` | `e5b5a27d57911b1f` | Open |
| 1301 | 2.17× | 69,720 | 32,118 | `a_run_4096` | `^\w+([.-]\w+)*$` | `dotnet_nested_repeat_unicode_anchored_000` | `7bfa14279a48a46b` | Open |
| 1302 | 2.17× | 69,718 | 32,118 | `a_run_4096` | `^[\w\.-]+$` | `dotnet_repeat_unicode_anchored_001` | `2b6bdd8de3d13234` | Open |
| 1303 | 2.17× | 69,675 | 32,100 | `a_run_4096` | `^[A-Za-z0-9]+(?:[._-](?:[A-Za-z0-9]+))*$` | `go_nested_repeat_ascii_anchored_000` | `a2682d03d0f02b15` | Open |
| 1304 | 2.17× | 69,675 | 32,100 | `a_run_4096` | `^[a-zA-Z0-9]+([-_][a-zA-Z0-9]+)*$` | `go_nested_repeat_ascii_anchored_000` | `df9cb259d3b0a622` | Open |
| 1305 | 2.17× | 69,675 | 32,100 | `a_run_4096` | `^([a-zA-Z0-9]+[-_])*[a-zA-Z0-9]+$` | `go_nested_repeat_ascii_anchored_001` | `1b49fb32b1c9fe00` | Open |
| 1306 | 2.17× | 1,360 | 628 | `pattern_text` | `((?:\b\|_)\d{1,3}(?:st\|th\|rd\|nd)(?:\b\|_))` | `dotnet_alternation_unicode_anchored_000` | `926b30de1e45ebc5` | Open |
| 1307 | 2.16× | 3,157 | 1,460 | `a_run_4096` | `When boot_configuration_database_protection is enabled` | `go_literal_ascii_000` | `66c7ab4017f6c3b9` | Open |
| 1308 | 2.16× | 3,152 | 1,460 | `a_run_4096` | `HLC upper bound delta -100 should be positive` | `go_literal_ascii_000` | `9b3c215d9e82bddd` | Open |
| 1309 | 2.15× | 123,397 | 57,365 | `ascii_prose` | ` \d+(\.\d +) +  ` | `dotnet_repeat_unicode_001` | `f4f2f203dda143e3` | Open |
| 1310 | 2.15× | 2,710 | 1,260 | `pattern_text` | `^/var/lib/(docker\|rancher\|kubelet)(/\|$)\|^/(boot\|etc)(/\|$)\|/docker(/var)?/aufs(/\|$)\|/\.timemachine` | `dotnet_alternation_ascii_anchored_001` | `b42309b043121cf0` | Open |
| 1311 | 2.15× | 3,868 | 1,802 | `literal_sparse` | `\b(?:ERR\|ERROR\|ERRCODE)[_-][A-Z0-9_]{2,}\b` | `go_alternation_ascii_anchored_001` | `14596387b2624af9` | Open |
| 1312 | 2.14× | 4,946 | 2,306 | `a_run_256` | `^\s*([\w\.\-_]+)\s*[=:]\s*(.*?)\s*([#;].*)?$` | `dotnet_nested_repeat_unicode_anchored_001` | `aedb8c9130cbaa8d` | Open |
| 1313 | 2.14× | 937 | 437 | `pattern_text` | `(?i)(?:^\|\s)CYCLE` | `go_alternation_unicode_anchored_003` | `25fa015669342b2b` | Open |
| 1314 | 2.14× | 1,863 | 869 | `pattern_text` | `(https*\|ftp)://[0-9A-Za-z.-]+/([A-Za-z]+)/v?([0-9A-Za-z_.-]+)/` | `go_alternation_ascii_000` | `1af6f777ec4e2b83` | Open |
| 1315 | 2.14× | 3,236 | 1,510 | `literal_sparse` | `(?i)\b((3D))\b` | `go_class_ascii_anchored_000` | `28a47629fe1d0c83` | Open |
| 1316 | 2.14× | 4,941 | 2,306 | `a_run_256` | `^az\.[a-z]+$\|^[a-z]+-[a-z\d]+$` | `dotnet_alternation_unicode_anchored_001` | `a29fb28969a8b8b8` | Open |
| 1317 | 2.14× | 3,109 | 1,451 | `a_run_4096` | `Error: Insufficient destination_datasource blocks` | `go_literal_ascii_000` | `3fe6e2835cac8b56` | Open |
| 1318 | 2.14× | 1,949 | 911 | `unicode_prose` | `^(?<name>.+?)(\sv(?<volume>[0-9]+))?(\sc(?<chapter>[0-9]+))?$` | `dotnet_nested_repeat_unicode_anchored_000` | `bf80febf560deb08` | Open |
| 1319 | 2.14× | 1,608 | 752 | `pattern_text` | `(?:\s\|^\|\(\|\[)([0-9a-f]{7,64})(?:\s\|$\|\)\|\]\|[.,:](\s\|$))` | `go_alternation_unicode_anchored_004` | `cef95c28538a9834` | Open |
| 1320 | 2.14× | 122,623 | 57,365 | `ascii_prose` | `(?<major>\d+)\.(?<minor>\d+)\.(?<patch>\d+\|x)` | `dotnet_alternation_unicode_000` | `a3cf9157fcdb0fc0` | Open |
| 1321 | 2.14× | 122,623 | 57,365 | `ascii_prose` | `(\d\.\d+)(?:\.\d+\|[a-z]+\d)` | `go_alternation_unicode_000` | `b81d50d9f705c7c7` | Open |
| 1322 | 2.14× | 122,601 | 57,365 | `ascii_prose` | `\d+(\.\d+)+` | `dotnet_nested_repeat_unicode_000` | `b0e173274f5ede81` | Open |
| 1323 | 2.14× | 2,161 | 1,012 | `pattern_text` | `(?:\s\|^\|\(\|\[)(@[-\w][-.\w]*?\|@[-\w][-.\w]*?/[-\w][-.\w]*?)(?:\s\|$\|[:,;.?!](\s\|$)\|'\|\)\|\])` | `go_alternation_unicode_anchored_003` | `803abe2f465f5adf` | Open |
| 1324 | 2.14× | 4,924 | 2,306 | `a_run_256` | `^([^/]+/[^/]+\|(The Go Pro\|Font Awesome ).+\|Build \{\{.+\}\}\|Copyright .+ the Syncthing Authors\.)$` | `go_alternation_unicode_anchored_000` | `9c133946eaa52820` | Open |
| 1325 | 2.13× | 4,923 | 2,306 | `a_run_256` | `^(?:(?:WARNING\|ERROR): )?(?<file>.+?)\((?<line>\d+)\,(?<col>\d+)\) : (?<kind>Warning\|Error) (?<code>[^:]+?): (?<message>.+)$` | `dotnet_alternation_unicode_anchored_001` | `c112977ae811c804` | Open |
| 1326 | 2.13× | 22,449 | 10,516 | `literal_sparse` | `\b(?:(?<q480p>480p\|640x480\|848x480)\|(?<q576p>576p)\|(?<q720p>720p\|1280x720)\|(?<q1080p>1080p\|1920x1080))\b` | `dotnet_alternation_ascii_anchored_000` | `98c1e5fcf9d4c030` | Open |
| 1327 | 2.13× | 4,912 | 2,302 | `a_run_256` | `` ["\s!#$%&'()*,./:;<=>?@\[\]\\^`’{}\|~-](?<followingLetter>\w)? `` | `dotnet_repeat_unicode_002` | `3288330c59c07f6a` | Open |
| 1328 | 2.12× | 3,316 | 1,561 | `pattern_text` | `[-._]{2,}\|[-._]$` | `go_alternation_ascii_anchored_001` | `5bc9eff5165f2edb` | Open |
| 1329 | 2.12× | 3,097 | 1,460 | `a_run_4096` | `Copyright \(C\) YEAR by AUTHOR EMAIL` | `go_literal_ascii_000` | `7053f7c5db5fe225` | Open |
| 1330 | 2.12× | 21,131 | 9,981 | `literal_sparse` | `HIDRATORRENTS\.ORG\|\[?Erai-raws\]?\|\[?Anime Time\]?\|COMANDO4K\.COM\|COMANDO\.TO\|VEMTORRENT\.COM\|VACATORRENT\.COM` | `dotnet_alternation_ascii_000` | `275c16a2c32de408` | Open |
| 1331 | 2.11× | 4,065 | 1,923 | `a_run_4096` | `[\r\n\t\u0085\u2028\u2029]` | `dotnet_class_unicode_000` | `974e694edb880b78` | Open |
| 1332 | 2.11× | 4,065 | 1,923 | `a_run_4096` | `['.\u0060\u00B4\u2018\u2019]` | `dotnet_class_unicode_000` | `2591593a83f2e323` | Open |
| 1333 | 2.11× | 551,736 | 261,165 | `ascii_prose` | `(?:^\|[^A-Za-z0-9_/])(/(?:api\|v\d+\|internal\|public\|graphql)[A-Za-z0-9_\-{}:./]*)` | `go_alternation_unicode_anchored_003` | `f4f809dc1004996c` | Open |
| 1334 | 2.11× | 1,061 | 504 | `pattern_text` | `(.*) \([ ]*AKA[ ]+(.*)\)` | `dotnet_repeat_unicode_001` | `8fff19bdbb9c7726` | Open |
| 1335 | 2.09× | 5,174 | 2,472 | `literal_sparse` | `(pi\|e)\s*(pi\|e)` | `dotnet_alternation_unicode_000` | `cda9eda0ca351f58` | Open |
| 1336 | 2.09× | 32,929 | 15,767 | `a_run_65536` | `(pi\|e)\s*(pi\|e)` | `dotnet_alternation_unicode_000` | `cda9eda0ca351f58` | Open |
| 1337 | 2.08× | 1,238 | 594 | `pattern_text` | `Id="[^"]*"` | `dotnet_repeat_unicode_005` | `55a50d76e11710fb` | Open |
| 1338 | 2.08× | 1,214 | 583 | `pattern_text` | `(?<key>\w+)="(?<value>[^"]*)"(?:,\|$)` | `dotnet_alternation_unicode_anchored_000` | `1f30a0bdc7c24dfc` | Open |
| 1339 | 2.08× | 2,800 | 1,347 | `pattern_text` | `&#x[0-9a-fA-F]*;\|\\u[0-9a-fA-F]{4}\|\\U[0-9a-fA-F]{8}\|\\x[0-9a-fA-F]{2}\|\\[0-7]{3}\|\\[abtnvfr]` | `go_alternation_ascii_000` | `fbdee78cdb4ff215` | Open |
| 1340 | 2.08× | 3,742 | 1,802 | `literal_sparse` | `\b(?:AKIA\|ASIA)[0-9A-Z]{16}\b` | `go_alternation_ascii_anchored_001` | `ae6268fe2a91643a` | Open |
| 1341 | 2.07× | 3,020 | 1,460 | `a_run_4096` | `LaTeX Warning: There were undefined references` | `go_literal_ascii_000` | `98863f44f474fa40` | Open |
| 1342 | 2.07× | 2,436 | 1,179 | `literal_dense` | `"/(home\|Users)/(?<secret>[^/"]+?)(/\|$)` | `dotnet_alternation_unicode_anchored_001` | `bdc11831a178d862` | Open |
| 1343 | 2.07× | 8,212 | 3,976 | `alternating` | `(?:^\|, )` | `go_alternation_ascii_anchored_001` | `683cb6a9614e59bb` | Open |
| 1344 | 2.06× | 551,736 | 267,309 | `ascii_prose` | `(?:^\|[^\w~./-])(~?/[\w~./+@-]+)` | `go_alternation_unicode_anchored_003` | `6a04a9d8969094a6` | Open |
| 1345 | 2.06× | 1,048,638 | 508,222 | `a_run_65536` | `(([=><%!])+\|)( \|)((\d\|_)+)` | `go_alternation_unicode_000` | `123192f4293be808` | Open |
| 1346 | 2.06× | 2,462 | 1,195 | `literal_sparse` | `(?i)<(script\|/script\|!--)` | `go_alternation_unicode_001` | `8651c3f0c0582f79` | Open |
| 1347 | 2.06× | 60,821 | 29,548 | `unicode_prose` | `(?i)token\|key\|secret\|password\|cookie\|auth` | `go_alternation_unicode_002` | `6572e78909d740c1` | Open |
| 1348 | 2.06× | 131,214 | 63,844 | `zero_run` | `\A[0-9]+(?:\.[0-9a-zA-Z]+)*(?:-[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?\z` | `go_nested_repeat_ascii_anchored_001` | `9d40be7e32dbf90c` | Open |
| 1349 | 2.05× | 131,214 | 63,856 | `literal_sparse` | `(([=><%!])+\|)( \|)((\d\|_)+)` | `go_alternation_unicode_000` | `123192f4293be808` | Open |
| 1350 | 2.05× | 9,918 | 4,827 | `unicode_prose` | `(?i)\b((HC))\b` | `go_class_ascii_anchored_000` | `3f15eee5607b15d1` | Open |
| 1351 | 2.05× | 131,102 | 63,826 | `literal_dense` | `(([=><%!])+\|)( \|)((\d\|_)+)` | `go_alternation_unicode_000` | `123192f4293be808` | Open |
| 1352 | 2.05× | 7,607 | 3,707 | `literal_sparse` | `[0-9]{2}[0-9]+[ip]` | `dotnet_repeat_ascii_000` | `e8b8b31d4f3e7563` | Open |
| 1353 | 2.05× | 139,311 | 68,009 | `space_run` | `\w+[+-]?\d+.*$` | `dotnet_repeat_unicode_anchored_004` | `9ec4c21c308ae83d` | Open |
| 1354 | 2.05× | 7,567 | 3,696 | `literal_dense` | `[0-9]{2}[0-9]+[ip]` | `dotnet_repeat_ascii_000` | `e8b8b31d4f3e7563` | Open |
| 1355 | 2.05× | 7,567 | 3,696 | `newline_run` | `[0-9]{2}[0-9]+[ip]` | `dotnet_repeat_ascii_000` | `e8b8b31d4f3e7563` | Open |
| 1356 | 2.05× | 7,567 | 3,696 | `space_run` | `[0-9]{2}[0-9]+[ip]` | `dotnet_repeat_ascii_000` | `e8b8b31d4f3e7563` | Open |
| 1357 | 2.05× | 65,598 | 32,062 | `a_run_4096` | `(([=><%!])+\|)( \|)((\d\|_)+)` | `go_alternation_unicode_000` | `123192f4293be808` | Open |
| 1358 | 2.04× | 2,981 | 1,460 | `a_run_4096` | `Invalid Solution Checker Rule Override` | `go_literal_ascii_001` | `ca0ee3906a41fcd6` | Open |
| 1359 | 2.04× | 10,474 | 5,130 | `a_run_4096` | `HIDRATORRENTS\.ORG\|\[?Erai-raws\]?\|\[?Anime Time\]?\|COMANDO4K\.COM\|COMANDO\.TO\|VEMTORRENT\.COM\|VACATORRENT\.COM` | `dotnet_alternation_ascii_000` | `275c16a2c32de408` | Open |
| 1360 | 2.04× | 2,273 | 1,114 | `pattern_text` | `(\s\|^)((?:password\|sslcert\|sslkey\|sslmode\|sslrootcert)\s?=\s?(?:(?:'(?:[^'\\]\|\\.)*')\|(?:\S+)))` | `go_alternation_unicode_anchored_000` | `8ae313f20d489d8f` | Open |
| 1361 | 2.04× | 2,426 | 1,189 | `space_run` | `(?i)<(script\|/script\|!--)` | `go_alternation_unicode_001` | `8651c3f0c0582f79` | Open |
| 1362 | 2.04× | 2,437 | 1,195 | `literal_dense` | `\x{1B}\[([0-9]+)?m` | `dotnet_nested_repeat_ascii_000` | `489ea64f95fedabb` | Open |
| 1363 | 2.04× | 1,827 | 896 | `unicode_prose` | `^(\s*(?<file>.*)?\((?<line>\d*)(,(?<column>\d*))?\)\s+)?:\s*(?<level>Error\|Warning)?\s*(?<number>.*):\s(?<message>.*)` | `dotnet_nested_repeat_unicode_anchored_001` | `7474686bebff1404` | Open |
| 1364 | 2.04× | 4,918 | 2,413 | `a_run_256` | `^((?<scheme>[^:/?#]+):)?(//(?<authority>[^/?#]*))?(?<path>[^?#]*)(\?(?<query>[^#]*))?(#(?<fragment>.*))?$` | `dotnet_nested_repeat_unicode_anchored_001` | `ef8a8737c5a36ca8` | Open |
| 1365 | 2.04× | 4,917 | 2,413 | `a_run_256` | `^(?<scheme>.*://)?(?<host>[^:]*)(?<port>:[0-9]{1,5})?$` | `dotnet_nested_repeat_unicode_anchored_001` | `86ee4509da39a24f` | Open |
| 1366 | 2.04× | 4,672 | 2,294 | `a_run_256` | `^[\/\\\$\%]+$\|^.*[<>].*$` | `dotnet_alternation_unicode_anchored_001` | `e1477baf5c40b5dc` | Open |
| 1367 | 2.04× | 2,432 | 1,195 | `newline_run` | `(?i)<(script\|/script\|!--)` | `go_alternation_unicode_001` | `8651c3f0c0582f79` | Open |
| 1368 | 2.04× | 2,432 | 1,195 | `zero_run` | `(?i)<(script\|/script\|!--)` | `go_alternation_unicode_001` | `8651c3f0c0582f79` | Open |
| 1369 | 2.03× | 14,497 | 7,127 | `alternating` | `(pi\|e)\s*(pi\|e)` | `dotnet_alternation_unicode_000` | `cda9eda0ca351f58` | Open |
| 1370 | 2.03× | 280 | 138 | `empty` | `spec\.spec\.devices\.requests\[(\d+)\]\.(deviceClassName\|selectors\|allocationMode\|count\|adminAccess\|tolerations\|derivedAttributes)` | `go_alternation_unicode_001` | `5032dd3381632c25` | Open |
| 1371 | 2.03× | 451,117 | 222,526 | `alternating` | `  ([A-Z0-9]+-form\|Byte\|Word\|Doubleword\|Halfword)($\| \[) ` | `go_alternation_ascii_anchored_001` | `56d09446773d5924` | Open |
| 1372 | 2.03× | 1,738 | 858 | `pattern_text` | `^(?<name>.+?)(\sv(?<volume>[0-9]+))?(\sc(?<chapter>[0-9]+))?$` | `dotnet_nested_repeat_unicode_anchored_000` | `bf80febf560deb08` | Open |
| 1373 | 2.02× | 525,171 | 259,391 | `unicode_prose` | `(([=><%!])+\|)( \|)((\d\|_)+)` | `go_alternation_unicode_000` | `123192f4293be808` | Open |
| 1374 | 2.02× | 2,934 | 1,451 | `a_run_4096` | `environment_name must not be empty` | `go_literal_ascii_001` | `e20d3f13a8f02fb0` | Open |
| 1375 | 2.02× | 279 | 138 | `empty` | `Matched (\d+) files` | `dotnet_repeat_unicode_003` | `ace8415a054855b8` | Open |
| 1376 | 2.02× | 44,864 | 22,260 | `unicode_prose` | `(?<role>system\|assistant\|user\|function\|developer):\s+` | `dotnet_alternation_unicode_000` | `ffc0e007a13d2b5b` | Open |
| 1377 | 2.01× | 4,699 | 2,340 | `a_run_256` | `\A(?:(0\|[1-9][0-9]*):)?[a-zA-Z0-9.+~]+(?:-[a-zA-Z0-9.+-~]+)?\z` | `go_nested_repeat_ascii_anchored_001` | `edaaf71c3224dc6e` | Open |
| 1378 | 2.01× | 277 | 138 | `empty` | ` HTTP/([0-9])  ` | `go_class_ascii_000` | `87e373cb3488672f` | Open |
| 1379 | 2.00× | 4,681 | 2,340 | `a_run_256` | `^[a-z0-9][a-z0-9_]*(/[a-z0-9][a-z0-9_]*)*$` | `go_nested_repeat_ascii_anchored_000` | `380068e42dce3e09` | Open |
| 1380 | 1.99× | 4,649 | 2,340 | `a_run_256` | `^[a-z0-9]+(-[a-z0-9]+)*$` | `go_nested_repeat_ascii_anchored_000` | `c1e0650c75770e8b` | Open |
| 1381 | 1.99× | 4,649 | 2,340 | `a_run_256` | `^[a-zA-Z0-9]+(-[a-zA-Z0-9]+)*$` | `go_nested_repeat_ascii_anchored_000` | `d61279dc704af0cb` | Open |
| 1382 | 1.99× | 4,649 | 2,340 | `a_run_256` | `^[a-z0-9]+(?:-[a-z0-9]+)*$` | `go_nested_repeat_ascii_anchored_001` | `ab8b0cc4b70ffb78` | Open |
| 1383 | 1.99× | 1,345 | 677 | `pattern_text` | `Duration:\s*(\d+:\d+:\d+\.\d+),\s*start:` | `dotnet_repeat_unicode_005` | `2f5c01989a292f2e` | Open |
| 1384 | 1.99× | 126,938 | 63,919 | `literal_sparse` | `(?i)(?:\b(?:analysis\|commentary\|final\|assistant\|user)\s+to\s*=\s*(?:functions\.[a-z0-9_-]+\|[a-z_]+)\|\bto\s*=\s*(?:functions\.[a-z0-9_-]+\|analysis\|commentary\|fin` … | `go_alternation_unicode_anchored_004` | `e5f4e9cbb1af0f8c` | Open |
| 1385 | 1.98× | 3,157 | 1,591 | `pattern_text` | `[0-9]{2}[0-9]+[ip]` | `dotnet_repeat_ascii_000` | `e8b8b31d4f3e7563` | Open |
| 1386 | 1.98× | 1,365 | 688 | `pattern_text` | `"SynoToken"\s?\:\s?"(?<token>[^"]+)"` | `dotnet_repeat_unicode_006` | `2032205c1e330cbd` | Open |
| 1387 | 1.98× | 7,105 | 3,585 | `literal_dense` | `[&\|<>()^%!"]` | `go_class_ascii_000` | `288ff79f097b11ea` | Open |
| 1388 | 1.98× | 273 | 138 | `empty` | `(?i)<(script\|/script\|!--)` | `go_alternation_unicode_001` | `8651c3f0c0582f79` | Open |
| 1389 | 1.98× | 573,737 | 290,141 | `unicode_prose` | `\p{Han}\|\p{Hangul}\|\p{Hiragana}\|\p{Katakana}` | `go_class_unicode_000` | `08d425d20ee00ab6` | Open |
| 1390 | 1.98× | 1,363 | 690 | `pattern_text` | `\["(boss_key\|boss_key_salt\|proxy\.proxy)",\d,"(?<secret>[^"]+?)"` | `dotnet_alternation_unicode_000` | `120e35e14d7d003a` | Open |
| 1391 | 1.97× | 2,381 | 1,206 | `pattern_text` | `(.*?)/providers/microsoft.apimanagement/service/(?<serviceName>[^/]+)/apiVersionSets/(?<apiVersionSetId>[^/]+)` | `dotnet_repeat_unicode_001` | `fcd8db640a56fb8d` | Open |
| 1392 | 1.97× | 146,024 | 74,100 | `a_run_65536` | `(?<role>system\|assistant\|user\|function\|developer):\s+` | `dotnet_alternation_unicode_000` | `ffc0e007a13d2b5b` | Open |
| 1393 | 1.97× | 293,470 | 149,118 | `ascii_prose` | `(?:\[?[SsEe]\d{2,4}){1,2}\]?` | `dotnet_nested_repeat_unicode_000` | `aaa750dbf1b47004` | Open |
| 1394 | 1.97× | 1,757 | 893 | `ascii_prose` | `^(?<PROPERTYNAME>[^=]*)\s*=\s*(?<PROPERTYVALUE>.*)$` | `dotnet_repeat_unicode_anchored_000` | `e2d499ec1e78f97f` | Open |
| 1395 | 1.96× | 145,516 | 74,100 | `a_run_65536` | `\b(?:WEB-DL\|BRRip\|HDRip\|WEBRip\|BluRay\|Torrent\|Download)\b` | `dotnet_alternation_ascii_anchored_000` | `74db94519ac764e2` | Open |
| 1396 | 1.96× | 43,068 | 21,972 | `ascii_prose` | `\b(?:WEB-DL\|BRRip\|HDRip\|WEBRip\|BluRay\|Torrent\|Download)\b` | `dotnet_alternation_ascii_anchored_000` | `74db94519ac764e2` | Open |
| 1397 | 1.96× | 63,944 | 32,628 | `alternating` | `(?<role>system\|assistant\|user\|function\|developer):\s+` | `dotnet_alternation_unicode_000` | `ffc0e007a13d2b5b` | Open |
| 1398 | 1.96× | 291,784 | 149,118 | `ascii_prose` | `((?:\b\|_)\d{1,3}(?:st\|th\|rd\|nd)(?:\b\|_))` | `dotnet_alternation_unicode_anchored_000` | `926b30de1e45ebc5` | Open |
| 1399 | 1.95× | 63,724 | 32,628 | `alternating` | `\b(?:WEB-DL\|BRRip\|HDRip\|WEBRip\|BluRay\|Torrent\|Download)\b` | `dotnet_alternation_ascii_anchored_000` | `74db94519ac764e2` | Open |
| 1400 | 1.95× | 269 | 138 | `empty` | `Cap\.\s*([\d_]+)` | `dotnet_repeat_unicode_005` | `166655c33e1c778f` | Open |
| 1401 | 1.94× | 919 | 473 | `pattern_text` | `([\s-])Х+([\s\)\]])` | `dotnet_repeat_unicode_001` | `c6d29849cd1e1e3c` | Open |
| 1402 | 1.94× | 43,276 | 22,338 | `unicode_prose` | `\b(?:WEB-DL\|BRRip\|HDRip\|WEBRip\|BluRay\|Torrent\|Download)\b` | `dotnet_alternation_ascii_anchored_000` | `74db94519ac764e2` | Open |
| 1403 | 1.94× | 1,733 | 895 | `pattern_text` | `(?:\s\|^\|\(\|\[\|\'\|\")([#!][0-9]+)(?:\s\|$\|\)\|\]\|\'\|\"\|[:;,.?!]\s\|[:;,.?!]$)` | `go_alternation_unicode_anchored_004` | `29ed5f6d18724209` | Open |
| 1404 | 1.94× | 13,571 | 7,013 | `a_run_65536` | `(?i)<svg` | `go_class_unicode_000` | `a257a3eed62dd954` | Open |
| 1405 | 1.93× | 983,121 | 508,260 | `a_run_65536` | `^[A-Za-z0-9][A-Za-z0-9._-]*(/[A-Za-z0-9][A-Za-z0-9._-]*)*$` | `go_nested_repeat_ascii_anchored_000` | `d296d4e4f8116f91` | Open |
| 1406 | 1.93× | 1,394 | 721 | `pattern_text` | `cache[ ]*["]([^"]*)["]` | `dotnet_repeat_unicode_006` | `5699c1726b9ed124` | Open |
| 1407 | 1.93× | 5,523 | 2,859 | `literal_sparse` | `(?i)(?:git\+)?(?:https?\|ftps?\|ssh\|git\|s3\|gs)://` | `go_alternation_unicode_001` | `c63e2e956dd54b60` | Open |
| 1408 | 1.93× | 6,925 | 3,585 | `literal_dense` | `[/\\<>:"\|?*]` | `go_class_ascii_000` | `259b11fbabe26365` | Open |
| 1409 | 1.93× | 6,925 | 3,585 | `literal_dense` | `[\\/:"<>\|?*]` | `go_class_ascii_000` | `31010c4420bc2685` | Open |
| 1410 | 1.93× | 2,949 | 1,528 | `a_run_4096` | `uid must be a non-empty string` | `go_literal_ascii_000` | `52ef24a1f379704c` | Open |
| 1411 | 1.93× | 291,357 | 151,090 | `unicode_prose` | `[^\x09\x0A\x0D\u0020-\uD7FF\uE000-\uFFFD]` | `dotnet_class_unicode_000` | `cfced97f146c237d` | Open |
| 1412 | 1.93× | 1,337 | 694 | `pattern_text` | `(?<prefix>\w+)?(?<equals>=?)'?\{(?<paramName>\w+)\}'?,?` | `dotnet_nested_repeat_unicode_000` | `a483acda3c24d836` | Open |
| 1413 | 1.93× | 122,961 | 63,844 | `literal_dense` | `^[A-Za-z0-9][A-Za-z0-9._-]*(/[A-Za-z0-9][A-Za-z0-9._-]*)*$` | `go_nested_repeat_ascii_anchored_000` | `d296d4e4f8116f91` | Open |
| 1414 | 1.93× | 122,957 | 63,844 | `zero_run` | `^[A-Za-z0-9][A-Za-z0-9._-]*(/[A-Za-z0-9][A-Za-z0-9._-]*)*$` | `go_nested_repeat_ascii_anchored_000` | `d296d4e4f8116f91` | Open |
| 1415 | 1.93× | 122,991 | 63,867 | `literal_sparse` | `^[A-Za-z0-9][A-Za-z0-9._-]*(/[A-Za-z0-9][A-Za-z0-9._-]*)*$` | `go_nested_repeat_ascii_anchored_000` | `d296d4e4f8116f91` | Open |
| 1416 | 1.92× | 1,400 | 728 | `pattern_text` | `source[ ]*["]([^"]*)["]` | `dotnet_repeat_unicode_006` | `a7be8f73594ca7e3` | Open |
| 1417 | 1.92× | 265 | 138 | `empty` | `\b-Rip\b` | `dotnet_assertion_ascii_anchored_000` | `39e49a5c85b93a2f` | Open |
| 1418 | 1.92× | 265 | 138 | `empty` | `\bBDMV\b` | `dotnet_assertion_ascii_anchored_000` | `ddfdd9126cdc5568` | Open |
| 1419 | 1.92× | 265 | 138 | `empty` | `\bBlu-ray Disc\b` | `dotnet_assertion_ascii_anchored_000` | `acf64e75d6e28f80` | Open |
| 1420 | 1.92× | 265 | 138 | `empty` | `\bDCOLON\b` | `dotnet_assertion_ascii_anchored_000` | `00854f065873c92e` | Open |
| 1421 | 1.92× | 265 | 138 | `empty` | `\bElement\b` | `dotnet_assertion_ascii_anchored_000` | `4c9211a3037db933` | Open |
| 1422 | 1.92× | 265 | 138 | `empty` | `\bELLIPSIS\b` | `dotnet_assertion_ascii_anchored_000` | `873c3a39624809a2` | Open |
| 1423 | 1.92× | 265 | 138 | `empty` | `\bHDTVRip\b` | `dotnet_assertion_ascii_anchored_000` | `a2f154ef2d10161e` | Open |
| 1424 | 1.92× | 265 | 138 | `empty` | `\bRUS\b` | `dotnet_assertion_ascii_anchored_000` | `f1f385824c81a195` | Open |
| 1425 | 1.92× | 265 | 138 | `empty` | `\bsample\b` | `dotnet_assertion_ascii_anchored_000` | `ac044d4b8f770c4f` | Open |
| 1426 | 1.92× | 265 | 138 | `empty` | `\bSD\b` | `dotnet_assertion_ascii_anchored_000` | `f97d4ac041c3f30e` | Open |
| 1427 | 1.92× | 265 | 138 | `empty` | `\bServer\b` | `dotnet_assertion_ascii_anchored_000` | `aac180273b4ffeea` | Open |
| 1428 | 1.92× | 265 | 138 | `empty` | `\bWEB-DLRip\b` | `dotnet_assertion_ascii_anchored_000` | `914b4d53fd650c5f` | Open |
| 1429 | 1.92× | 265 | 138 | `empty` | `\bWEBDL\b` | `dotnet_assertion_ascii_anchored_000` | `2d5d12f39d66ea35` | Open |
| 1430 | 1.92× | 265 | 138 | `empty` | `\bWEBDLRip\b` | `dotnet_assertion_ascii_anchored_000` | `376d0b268faf59f8` | Open |
| 1431 | 1.92× | 265 | 138 | `empty` | `upgradeStatus = (\d)` | `go_class_unicode_000` | `e79d79279b60dc69` | Open |
| 1432 | 1.92× | 5,391 | 2,809 | `literal_sparse` | `already being monitored` | `go_literal_ascii_001` | `e1b970ad5ae93bff` | Open |
| 1433 | 1.92× | 61,521 | 32,100 | `a_run_4096` | `^[A-Za-z0-9][A-Za-z0-9._-]*(/[A-Za-z0-9][A-Za-z0-9._-]*)*$` | `go_nested_repeat_ascii_anchored_000` | `d296d4e4f8116f91` | Open |
| 1434 | 1.91× | 426,028 | 222,526 | `alternating` | `(\([\p{IsCyrillic}\W]+\))\|(^[\p{IsCyrillic}\W\d]+\/ )\|([\p{IsCyrillic} \-]+,+)\|([\p{IsCyrillic}]+)` | `dotnet_alternation_unicode_anchored_001` | `1a2f5cbdcc293443` | Open |
| 1435 | 1.91× | 18,344 | 9,588 | `newline_run` | `(?<role>system\|assistant\|user\|function\|developer):\s+` | `dotnet_alternation_unicode_000` | `ffc0e007a13d2b5b` | Open |
| 1436 | 1.91× | 18,344 | 9,588 | `space_run` | `(?<role>system\|assistant\|user\|function\|developer):\s+` | `dotnet_alternation_unicode_000` | `ffc0e007a13d2b5b` | Open |
| 1437 | 1.91× | 18,344 | 9,588 | `zero_run` | `(?<role>system\|assistant\|user\|function\|developer):\s+` | `dotnet_alternation_unicode_000` | `ffc0e007a13d2b5b` | Open |
| 1438 | 1.91× | 1,711 | 895 | `pattern_text` | `"?method"?\s*:\s*"(getTorrents)",\s*"?params"?\s*:\s*\[\s*"(?<secret>[^"]+?)"` | `dotnet_repeat_unicode_002` | `c1eda0c198c3d8d5` | Open |
| 1439 | 1.91× | 18,557 | 9,712 | `literal_sparse` | `(?<role>system\|assistant\|user\|function\|developer):\s+` | `dotnet_alternation_unicode_000` | `ffc0e007a13d2b5b` | Open |
| 1440 | 1.91× | 1,005 | 526 | `pattern_text` | `(?m)^(\s*--.*\|\s*)$` | `go_alternation_unicode_anchored_002` | `612c3770aa230a87` | Open |
| 1441 | 1.91× | 821 | 430 | `pattern_text` | `sq(s\|μm\|mm\|cm\|dm\|m\|km\|mil\|in\|ft\|yd\|mi\|nmi)` | `dotnet_alternation_unicode_000` | `ea226919a81534ae` | Open |
| 1442 | 1.91× | 4,395 | 2,302 | `a_run_256` | `(?i)(?:\b(?:analysis\|commentary\|final\|assistant\|user)\s+to\s*=\s*(?:functions\.[a-z0-9_-]+\|[a-z_]+)\|\bto\s*=\s*(?:functions\.[a-z0-9_-]+\|analysis\|commentary\|fin` … | `go_alternation_unicode_anchored_004` | `e5f4e9cbb1af0f8c` | Open |
| 1443 | 1.91× | 42,484 | 22,269 | `unicode_prose` | `(?i)\b((xvid\|[hx]\.?26[45]))\b` | `go_alternation_ascii_anchored_000` | `8fb89032a90976ed` | Open |
| 1444 | 1.91× | 18,284 | 9,588 | `newline_run` | `\b(?:WEB-DL\|BRRip\|HDRip\|WEBRip\|BluRay\|Torrent\|Download)\b` | `dotnet_alternation_ascii_anchored_000` | `74db94519ac764e2` | Open |
| 1445 | 1.91× | 18,284 | 9,588 | `space_run` | `\b(?:WEB-DL\|BRRip\|HDRip\|WEBRip\|BluRay\|Torrent\|Download)\b` | `dotnet_alternation_ascii_anchored_000` | `74db94519ac764e2` | Open |
| 1446 | 1.91× | 18,284 | 9,588 | `zero_run` | `\b(?:WEB-DL\|BRRip\|HDRip\|WEBRip\|BluRay\|Torrent\|Download)\b` | `dotnet_alternation_ascii_anchored_000` | `74db94519ac764e2` | Open |
| 1447 | 1.91× | 106,090 | 55,663 | `a_run_65536` | `\b(?:Legendado\|Leg\|Dublado\|Dub\|[AÁ]udio)\b` | `dotnet_alternation_unicode_anchored_001` | `e5d41db3cafdd14a` | Open |
| 1448 | 1.91× | 263 | 138 | `empty` | `\bКураж-Бамбей\b` | `dotnet_assertion_unicode_anchored_000` | `367c0f6c02db4a8b` | Open |
| 1449 | 1.90× | 475,066 | 249,919 | `unicode_prose` | `\d+(\.*\d+)+` | `dotnet_nested_repeat_unicode_000` | `9320bebec733d35b` | Open |
| 1450 | 1.90× | 1,617 | 851 | `pattern_text` | `(?i)\b((REPACK))\b` | `go_class_unicode_anchored_000` | `a37aa53a97b8562c` | Open |
| 1451 | 1.90× | 4,440 | 2,340 | `a_run_256` | `^[A-Za-z][A-Za-z0-9_./-]*$` | `dotnet_repeat_ascii_anchored_000` | `8f2fc49254fde5c2` | Open |
| 1452 | 1.90× | 3,855 | 2,032 | `a_run_4096` | `[0-9]{2}[0-9]+[ip]` | `dotnet_repeat_ascii_000` | `e8b8b31d4f3e7563` | Open |
| 1453 | 1.90× | 4,438 | 2,340 | `a_run_256` | `^[0-9a-zA-Z-_.:/]+$` | `dotnet_repeat_ascii_anchored_000` | `102a7ffc19ad6e5b` | Open |
| 1454 | 1.90× | 4,438 | 2,340 | `a_run_256` | `^[-_a-z0-9.]+$` | `dotnet_repeat_ascii_anchored_000` | `a806b8543031d212` | Open |
| 1455 | 1.90× | 4,438 | 2,340 | `a_run_256` | `^[a-zA-Z0-9\.\-]+$` | `dotnet_repeat_ascii_anchored_000` | `818d3332ce132867` | Open |
| 1456 | 1.90× | 4,438 | 2,340 | `a_run_256` | `^[a-zA-Z0-9\.\-/]+$` | `dotnet_repeat_ascii_anchored_000` | `a3a1c2be15ae8b36` | Open |
| 1457 | 1.90× | 4,438 | 2,340 | `a_run_256` | `^([A-Za-z0-9-_]+)$` | `dotnet_repeat_ascii_anchored_000` | `faa50d11f0f0d1db` | Open |
| 1458 | 1.90× | 4,438 | 2,340 | `a_run_256` | `^[a-zA-Z0-9\.\-\s\+\(\)]+$` | `dotnet_repeat_unicode_anchored_001` | `8d36e1df54d555b2` | Open |
| 1459 | 1.90× | 4,437 | 2,340 | `a_run_256` | `^[\S]+$` | `dotnet_repeat_unicode_anchored_001` | `b4553aa67e910d69` | Open |
| 1460 | 1.89× | 1,301 | 687 | `pattern_text` | `(?m)(\/\*[\s\S]*?\*\/)\|(--.+$)` | `go_alternation_unicode_anchored_004` | `f380860e5997a522` | Open |
| 1461 | 1.89× | 261 | 138 | `empty` | `\bbot\b` | `go_assertion_ascii_anchored_001` | `0f1754ac6005084a` | Open |
| 1462 | 1.89× | 261 | 138 | `empty` | `\bEND\b` | `go_assertion_ascii_anchored_001` | `cf201a2e6a004e3a` | Open |
| 1463 | 1.89× | 261 | 138 | `empty` | `\bforbidden\b` | `go_assertion_ascii_anchored_001` | `b8d1ef0325cb0b4a` | Open |
| 1464 | 1.89× | 261 | 138 | `empty` | `\bNAME\b` | `go_assertion_ascii_anchored_001` | `26560ab18de13382` | Open |
| 1465 | 1.89× | 261 | 138 | `empty` | `\bNOT\b` | `go_assertion_ascii_anchored_001` | `38bf6537df4f8b86` | Open |
| 1466 | 1.89× | 261 | 138 | `empty` | `\bunauthorized\b` | `go_assertion_ascii_anchored_001` | `e0eba6f912f0464f` | Open |
| 1467 | 1.88× | 1,562 | 829 | `pattern_text` | `^(?<PROPERTYNAME>[^=]*)\s*=\s*(?<PROPERTYVALUE>.*)$` | `dotnet_repeat_unicode_anchored_000` | `e2d499ec1e78f97f` | Open |
| 1468 | 1.88× | 4,441 | 2,358 | `a_run_256` | `^[\p{L}\p{Nl}_][\p{L}\p{Nl}\p{Nd}\p{Pc}\p{Mn}\p{Mc}\p{Cf}_]*(?:\.[\p{L}\p{Nl}_][\p{L}\p{Nl}\p{Nd}\p{Pc}\p{Mn}\p{Mc}\p{Cf}_]*)*$` | `dotnet_nested_repeat_unicode_anchored_001` | `e5b5a27d57911b1f` | Open |
| 1469 | 1.88× | 4,440 | 2,358 | `a_run_256` | `^\w+([.-]\w+)*$` | `dotnet_nested_repeat_unicode_anchored_000` | `7bfa14279a48a46b` | Open |
| 1470 | 1.88× | 2,415 | 1,283 | `pattern_text` | `^(?:(?:WARNING\|ERROR): )?(?<file>.+?)\((?<line>\d+)\,(?<col>\d+)\) : (?<kind>Warning\|Error) (?<code>[^:]+?): (?<message>.+)$` | `dotnet_alternation_unicode_anchored_001` | `c112977ae811c804` | Open |
| 1471 | 1.88× | 4,438 | 2,358 | `a_run_256` | `^[\w\.-]+$` | `dotnet_repeat_unicode_anchored_001` | `2b6bdd8de3d13234` | Open |
| 1472 | 1.88× | 4,395 | 2,340 | `a_run_256` | `^[A-Za-z0-9]+(?:[._-](?:[A-Za-z0-9]+))*$` | `go_nested_repeat_ascii_anchored_000` | `a2682d03d0f02b15` | Open |
| 1473 | 1.88× | 4,395 | 2,340 | `a_run_256` | `^[a-zA-Z0-9]+([-_][a-zA-Z0-9]+)*$` | `go_nested_repeat_ascii_anchored_000` | `df9cb259d3b0a622` | Open |
| 1474 | 1.88× | 4,395 | 2,340 | `a_run_256` | `^([a-zA-Z0-9]+[-_])*[a-zA-Z0-9]+$` | `go_nested_repeat_ascii_anchored_001` | `1b49fb32b1c9fe00` | Open |
| 1475 | 1.87× | 50,237 | 26,883 | `a_run_65536` | `[\+\{\\\[\\|\(\)\.\^\$]` | `dotnet_class_ascii_000` | `431dc96f9e1e3e37` | Open |
| 1476 | 1.87× | 1,124,567 | 602,209 | `literal_dense` | `(pi\|e)\s*(pi\|e)` | `dotnet_alternation_unicode_000` | `cda9eda0ca351f58` | Open |
| 1477 | 1.87× | 845 | 453 | `pattern_text` | `([\s-])Х+([\)\]])` | `dotnet_repeat_unicode_001` | `c1f535c6682a2c79` | Open |
| 1478 | 1.87× | 2,076 | 1,113 | `pattern_text` | `(\([\p{IsCyrillic}\W]+\))\|(^[\p{IsCyrillic}\W\d]+\/ )\|([\p{IsCyrillic} \-]+,+)\|([\p{IsCyrillic}]+)` | `dotnet_alternation_unicode_anchored_001` | `1a2f5cbdcc293443` | Open |
| 1479 | 1.86× | 1,229 | 659 | `pattern_text` | `Stream #\d+:\d+(?:\(.+?\))?: Audio: (?<Codec>.+?)(?: \(\|,)` | `dotnet_nested_repeat_unicode_001` | `6e10ed4e0010448e` | Open |
| 1480 | 1.86× | 40,908 | 21,972 | `ascii_prose` | `\b(?:(?<x264>x264)\|(?<h264>h264)\|(?<xvidhd>XvidHD)\|(?<xvid>Xvid)\|(?<divx>divx))\b` | `dotnet_alternation_ascii_anchored_000` | `0a2ecea4c04dd495` | Open |
| 1481 | 1.86× | 6,696 | 3,598 | `literal_sparse` | `[\+\{\\\[\\|\(\)\.\^\$]` | `dotnet_class_ascii_000` | `431dc96f9e1e3e37` | Open |
| 1482 | 1.86× | 6,083 | 3,269 | `alternating` | `(?i)<svg` | `go_class_unicode_000` | `a257a3eed62dd954` | Open |
| 1483 | 1.86× | 2,072 | 1,114 | `pattern_text` | `(?i)(^\|[^A-Za-z])(["']?)([A-Za-z][A-Za-z0-9_.-]*)(["']?)(\s*[:=]\s*)("[^"]*"\|'[^']*'\|[^\s,;}]+)` | `go_alternation_unicode_anchored_000` | `41528b024642653e` | Open |
| 1484 | 1.86× | 1,486 | 800 | `pattern_text` | `(?:CREATE (?:UNIQUE )?INDEX\|CONSTRAINT)\s+"([^"]+)"` | `go_alternation_unicode_001` | `3af6bf56682fc698` | Open |
| 1485 | 1.86× | 1,060 | 571 | `pattern_text` | `([\?&])(?:tls=custom)($\|&)` | `go_alternation_ascii_anchored_000` | `4a53be225dc708cf` | Open |
| 1486 | 1.85× | 2,605 | 1,406 | `pattern_text` | `(?:^\|[^A-Za-z0-9_/])(/(?:api\|v\d+\|internal\|public\|graphql)[A-Za-z0-9_\-{}:./]*)` | `go_alternation_unicode_anchored_003` | `f4f809dc1004996c` | Open |
| 1487 | 1.85× | 9,224 | 4,980 | `a_run_4096` | `(?<role>system\|assistant\|user\|function\|developer):\s+` | `dotnet_alternation_unicode_000` | `ffc0e007a13d2b5b` | Open |
| 1488 | 1.85× | 5,625 | 3,040 | `unicode_prose` | `(?:^\|, )` | `go_alternation_ascii_anchored_001` | `683cb6a9614e59bb` | Open |
| 1489 | 1.85× | 22,013 | 11,907 | `alternating` | `[\+\{\\\[\\|\(\)\.\^\$]` | `dotnet_class_ascii_000` | `431dc96f9e1e3e37` | Open |
| 1490 | 1.85× | 988 | 535 | `pattern_text` | `(?:^\|\s)(<[^>]+>\|\[[^\]]+\])` | `go_alternation_unicode_anchored_003` | `243153e4caf558ce` | Open |
| 1491 | 1.85× | 9,196 | 4,980 | `a_run_4096` | `\b(?:WEB-DL\|BRRip\|HDRip\|WEBRip\|BluRay\|Torrent\|Download)\b` | `dotnet_alternation_ascii_anchored_000` | `74db94519ac764e2` | Open |
| 1492 | 1.84× | 254 | 138 | `empty` | `(?i)(?:git\+)?(?:https?\|ftps?\|ssh\|git\|s3\|gs)://` | `go_alternation_unicode_001` | `c63e2e956dd54b60` | Open |
| 1493 | 1.84× | 1,111 | 604 | `ascii_prose` | `(-(trailer\|other\|behindthescenes\|deleted\|featurette\|interview\|scene\|short)\.[^.]+$)` | `dotnet_alternation_unicode_anchored_000` | `774cfe3ded87b4d9` | Open |
| 1494 | 1.84× | 5,548 | 3,020 | `ascii_prose` | `(?:^\|, )` | `go_alternation_ascii_anchored_001` | `683cb6a9614e59bb` | Open |
| 1495 | 1.83× | 13,354 | 7,279 | `newline_run` | `\b(?:Legendado\|Leg\|Dublado\|Dub\|[AÁ]udio)\b` | `dotnet_alternation_unicode_anchored_001` | `e5d41db3cafdd14a` | Open |
| 1496 | 1.83× | 13,354 | 7,279 | `space_run` | `\b(?:Legendado\|Leg\|Dublado\|Dub\|[AÁ]udio)\b` | `dotnet_alternation_unicode_anchored_001` | `e5d41db3cafdd14a` | Open |
| 1497 | 1.83× | 13,354 | 7,279 | `zero_run` | `\b(?:Legendado\|Leg\|Dublado\|Dub\|[AÁ]udio)\b` | `dotnet_alternation_unicode_anchored_001` | `e5d41db3cafdd14a` | Open |
| 1498 | 1.83× | 40,105 | 21,872 | `ascii_prose` | `Invalid zone plan for action\|failed to make http request` | `go_alternation_ascii_000` | `41fad77c412c1e41` | Open |
| 1499 | 1.83× | 253 | 138 | `empty` | `` (?i)/\*![0-9]* *DEFINER *= *[^*]*\*/\|DEFINER *= *`[^`]*`@`[^`]*` `` | `go_alternation_unicode_002` | `712c7adf97e4f809` | Open |
| 1500 | 1.83× | 4,257 | 2,327 | `space_run` | `(pi\|e)\s*(pi\|e)` | `dotnet_alternation_unicode_000` | `cda9eda0ca351f58` | Open |
| 1501 | 1.83× | 1,032 | 565 | `pattern_text` | `[/\\]((?:\.\.\|node_modules)[/\\][\w@][\w@./\\-]*)` | `go_alternation_unicode_000` | `2b6c5bc828fa1a3a` | Open |
| 1502 | 1.83× | 473,696 | 259,391 | `unicode_prose` | `(\d+)(?:[-–—](\d+))?` | `dotnet_nested_repeat_unicode_000` | `4da12a10275daad6` | Open |
| 1503 | 1.83× | 1,694 | 928 | `pattern_text` | `^(?<title>.+?)[_. ](?<absoluteepisode>\d{1,4})(?:[_. ]+)(?:BLM\|B[oö]l[uü]m)` | `dotnet_alternation_unicode_anchored_000` | `30f6e9ef1918d1fb` | Open |
| 1504 | 1.82× | 2,221 | 1,217 | `pattern_text` | `(.*?)/galleries/(?<galleryName>[^/]+)/inVMAccessControlProfiles/(?<profileName>[^/]+)/versions/(?<versionName>[^/]+)` | `dotnet_repeat_unicode_000` | `4aa046fd8b2a2bff` | Open |
| 1505 | 1.82× | 2,646 | 1,451 | `a_run_4096` | `VALIDATION_ACTION_INSPECT_NOT_ALLOWED` | `go_literal_ascii_000` | `b0bd91d2869dbae3` | Open |
| 1506 | 1.82× | 4,257 | 2,337 | `newline_run` | `(pi\|e)\s*(pi\|e)` | `dotnet_alternation_unicode_000` | `cda9eda0ca351f58` | Open |
| 1507 | 1.82× | 4,257 | 2,337 | `zero_run` | `(pi\|e)\s*(pi\|e)` | `dotnet_alternation_unicode_000` | `cda9eda0ca351f58` | Open |
| 1508 | 1.82× | 116,777 | 64,151 | `literal_dense` | `\b(?:WEB-DL\|BRRip\|HDRip\|WEBRip\|BluRay\|Torrent\|Download)\b` | `dotnet_alternation_ascii_anchored_000` | `74db94519ac764e2` | Open |
| 1509 | 1.82× | 40,315 | 22,160 | `unicode_prose` | `Invalid zone plan for action\|failed to make http request` | `go_alternation_ascii_000` | `41fad77c412c1e41` | Open |
| 1510 | 1.82× | 251 | 138 | `empty` | `\{Air(\s\|\W\|_)Date\}` | `dotnet_alternation_unicode_000` | `94c71e3e67ad4339` | Open |
| 1511 | 1.82× | 134,762 | 74,100 | `a_run_65536` | `\b(?:(?<x264>x264)\|(?<h264>h264)\|(?<xvidhd>XvidHD)\|(?<xvid>Xvid)\|(?<divx>divx))\b` | `dotnet_alternation_ascii_anchored_000` | `0a2ecea4c04dd495` | Open |
| 1512 | 1.82× | 2,778 | 1,528 | `a_run_4096` | `Invalid Attribute Combination` | `go_literal_ascii_000` | `228cfbb90a42b1a7` | Open |
| 1513 | 1.82× | 430,177 | 236,969 | `alternating` | `(\+.*\|[.-]dev\..*)$` | `go_alternation_unicode_anchored_000` | `79b5d7aef6ff9cb7` | Open |
| 1514 | 1.81× | 250 | 138 | `empty` | `spec\.devices\.requests\[(\d+)\]\.(deviceClassName\|selectors\|allocationMode\|count\|adminAccess\|tolerations\|derivedAttributes)` | `go_alternation_unicode_001` | `87c049630fd8dcbc` | Open |
| 1515 | 1.81× | 18,481 | 10,202 | `literal_sparse` | `\b(?:WEB-DL\|BRRip\|HDRip\|WEBRip\|BluRay\|Torrent\|Download)\b` | `dotnet_alternation_ascii_anchored_000` | `74db94519ac764e2` | Open |
| 1516 | 1.81× | 59,018 | 32,628 | `alternating` | `\b(?:(?<x264>x264)\|(?<h264>h264)\|(?<xvidhd>XvidHD)\|(?<xvid>Xvid)\|(?<divx>divx))\b` | `dotnet_alternation_ascii_anchored_000` | `0a2ecea4c04dd495` | Open |
| 1517 | 1.81× | 122,980 | 68,009 | `zero_run` | ``` ``\d+$ ``` | `dotnet_repeat_unicode_anchored_005` | `8fcf5cb2d441aa0a` | Open |
| 1518 | 1.81× | 4,149 | 2,296 | `a_run_256` | `^[^\x00-\x1f"\\/:\|<>?*\uE000-\uF8FF]{1,255}$` | `dotnet_repeat_unicode_anchored_001` | `1d4f66f469aa1f4c` | Open |
| 1519 | 1.81× | 2,760 | 1,528 | `a_run_4096` | `"EventType":"client_` | `go_literal_ascii_000` | `1c072caa1fdffb55` | Open |
| 1520 | 1.81× | 4,158 | 2,302 | `a_run_256` | `(([=><%!])+\|)( \|)((\d\|_)+)` | `go_alternation_unicode_000` | `123192f4293be808` | Open |
| 1521 | 1.81× | 917,549 | 508,210 | `a_run_65536` | `[\s@=/]` | `dotnet_class_unicode_000` | `aa17603fe49c597c` | Open |
| 1522 | 1.81× | 917,549 | 508,210 | `a_run_65536` | `[\s\\/:?*]` | `go_class_unicode_001` | `4e94beb83a4c6386` | Open |
| 1523 | 1.81× | 917,549 | 508,210 | `a_run_65536` | `[\s~+]` | `go_class_unicode_002` | `fa4b5f4ede94746b` | Open |
| 1524 | 1.81× | 917,541 | 508,210 | `a_run_65536` | `[^A-Za-z0-9_.,:/\@-￿FFFF\n-]` | `go_class_unicode_001` | `d6dbef55502a8646` | Open |
| 1525 | 1.81× | 917,536 | 508,210 | `a_run_65536` | `[[:^ascii:]/\\<>:"\|?*]` | `go_class_unicode_001` | `2def76cda7b53012` | Open |
| 1526 | 1.81× | 917,550 | 508,222 | `a_run_65536` | `[^-\w.]` | `go_class_unicode_001` | `3afc99f6ee35af37` | Open |
| 1527 | 1.81× | 917,550 | 508,222 | `a_run_65536` | `[^\w.-_]` | `go_class_unicode_001` | `3b62754907622e84` | Open |
| 1528 | 1.81× | 917,549 | 508,222 | `a_run_65536` | `\s\|_\|\W` | `dotnet_alternation_unicode_001` | `2d43f418fb936bfa` | Open |
| 1529 | 1.81× | 917,549 | 508,222 | `a_run_65536` | `[^a-zA-Z0-9-:._=\p{L}]` | `go_class_unicode_001` | `63a482af13914250` | Open |
| 1530 | 1.81× | 917,549 | 508,222 | `a_run_65536` | `[^a-zA-Z0-9-_./\p{L}]` | `go_class_unicode_001` | `826d40e42b993688` | Open |
| 1531 | 1.81× | 917,549 | 508,222 | `a_run_65536` | `[^_\pN\pL]` | `go_class_unicode_001` | `4959136dea049e9a` | Open |
| 1532 | 1.81× | 917,549 | 508,222 | `a_run_65536` | `[^\w-]` | `go_class_unicode_001` | `8d8e75dc547d28ff` | Open |
| 1533 | 1.81× | 917,549 | 508,222 | `a_run_65536` | `[^\w.]` | `go_class_unicode_001` | `8d98b5dc5485ea44` | Open |
| 1534 | 1.81× | 917,548 | 508,222 | `a_run_65536` | `(\([\p{IsCyrillic}\W]+\))\|(^[\p{IsCyrillic}\W\d]+\/ )\|([\p{IsCyrillic} \-]+,+)\|([\p{IsCyrillic}]+)` | `dotnet_alternation_unicode_anchored_001` | `1a2f5cbdcc293443` | Open |
| 1535 | 1.81× | 917,548 | 508,222 | `a_run_65536` | `[^\p{L}\p{N}\s]` | `dotnet_class_unicode_000` | `69c9a674fe03ba1e` | Open |
| 1536 | 1.81× | 917,548 | 508,222 | `a_run_65536` | `[^\w_]` | `dotnet_class_unicode_000` | `8d5f79dc5455bf09` | Open |
| 1537 | 1.81× | 917,548 | 508,222 | `a_run_65536` | `[^\pL\pN_.-]` | `go_class_unicode_001` | `3c7b8c6bb67a9bcd` | Open |
| 1538 | 1.81× | 917,544 | 508,222 | `a_run_65536` | `[^a-zA-Z\d_.-]` | `go_class_unicode_001` | `97aa36878340c22f` | Open |
| 1539 | 1.81× | 917,544 | 508,222 | `a_run_65536` | `[^ -:<-~\p{L}]` | `go_class_unicode_002` | `f4d0bc8405dd559b` | Open |
| 1540 | 1.80× | 4,211 | 2,333 | `unicode_prose` | `(?i)<svg` | `go_class_unicode_000` | `a257a3eed62dd954` | Open |
| 1541 | 1.80× | 249 | 138 | `empty` | `portable[\d\.]*-` | `dotnet_repeat_unicode_005` | `abd8093536927775` | Open |
| 1542 | 1.80× | 401,440 | 222,514 | `alternating` | `[[:^ascii:]/\\<>:"\|?*]` | `go_class_unicode_001` | `2def76cda7b53012` | Open |
| 1543 | 1.80× | 401,448 | 222,526 | `alternating` | `[^ -:<-~\p{L}]` | `go_class_unicode_002` | `f4d0bc8405dd559b` | Open |
| 1544 | 1.80× | 4,172 | 2,313 | `ascii_prose` | `(?i)<svg` | `go_class_unicode_000` | `a257a3eed62dd954` | Open |
| 1545 | 1.80× | 1,702 | 946 | `pattern_text` | `(\w+)\.forEach\s*\{\s*(?:\$0\|it)\s*\(` | `go_alternation_unicode_000` | `466b64c1fdd203bd` | Open |
| 1546 | 1.80× | 1,639 | 911 | `unicode_prose` | `^(?<code>.*?)\r?\n\r?\n(?<remarks>.*)$` | `dotnet_repeat_unicode_anchored_000` | `84c793032434d89c` | Open |
| 1547 | 1.80× | 114,803 | 63,832 | `literal_sparse` | `[\s@=/]` | `dotnet_class_unicode_000` | `aa17603fe49c597c` | Open |
| 1548 | 1.80× | 114,803 | 63,832 | `literal_sparse` | `[\s\\/:?*]` | `go_class_unicode_001` | `4e94beb83a4c6386` | Open |
| 1549 | 1.80× | 114,803 | 63,832 | `literal_sparse` | `[\s~+]` | `go_class_unicode_002` | `fa4b5f4ede94746b` | Open |
| 1550 | 1.80× | 114,733 | 63,794 | `zero_run` | `[\s@=/]` | `dotnet_class_unicode_000` | `aa17603fe49c597c` | Open |
| 1551 | 1.80× | 114,733 | 63,794 | `zero_run` | `[\s\\/:?*]` | `go_class_unicode_001` | `4e94beb83a4c6386` | Open |
| 1552 | 1.80× | 114,733 | 63,794 | `zero_run` | `[\s~+]` | `go_class_unicode_002` | `fa4b5f4ede94746b` | Open |
| 1553 | 1.80× | 114,781 | 63,825 | `literal_sparse` | `[^A-Za-z0-9_.,:/\@-￿FFFF\n-]` | `go_class_unicode_001` | `d6dbef55502a8646` | Open |
| 1554 | 1.80× | 114,725 | 63,794 | `literal_dense` | `[^A-Za-z0-9_.,:/\@-￿FFFF\n-]` | `go_class_unicode_001` | `d6dbef55502a8646` | Open |
| 1555 | 1.80× | 114,725 | 63,794 | `newline_run` | `[^A-Za-z0-9_.,:/\@-￿FFFF\n-]` | `go_class_unicode_001` | `d6dbef55502a8646` | Open |
| 1556 | 1.80× | 114,725 | 63,794 | `zero_run` | `[^A-Za-z0-9_.,:/\@-￿FFFF\n-]` | `go_class_unicode_001` | `d6dbef55502a8646` | Open |
| 1557 | 1.80× | 114,790 | 63,832 | `literal_sparse` | `[[:^ascii:]/\\<>:"\|?*]` | `go_class_unicode_001` | `2def76cda7b53012` | Open |
| 1558 | 1.80× | 114,720 | 63,794 | `newline_run` | `[[:^ascii:]/\\<>:"\|?*]` | `go_class_unicode_001` | `2def76cda7b53012` | Open |
| 1559 | 1.80× | 114,720 | 63,794 | `space_run` | `[[:^ascii:]/\\<>:"\|?*]` | `go_class_unicode_001` | `2def76cda7b53012` | Open |
| 1560 | 1.80× | 114,720 | 63,794 | `zero_run` | `[[:^ascii:]/\\<>:"\|?*]` | `go_class_unicode_001` | `2def76cda7b53012` | Open |
| 1561 | 1.80× | 114,705 | 63,786 | `literal_dense` | `[\s@=/]` | `dotnet_class_unicode_000` | `aa17603fe49c597c` | Open |
| 1562 | 1.80× | 114,705 | 63,786 | `literal_dense` | `[\s\\/:?*]` | `go_class_unicode_001` | `4e94beb83a4c6386` | Open |
| 1563 | 1.80× | 114,705 | 63,786 | `literal_dense` | `[\s~+]` | `go_class_unicode_002` | `fa4b5f4ede94746b` | Open |
| 1564 | 1.80× | 114,734 | 63,806 | `zero_run` | `[^-\w.]` | `go_class_unicode_001` | `3afc99f6ee35af37` | Open |
| 1565 | 1.80× | 114,734 | 63,806 | `zero_run` | `[^\w.-_]` | `go_class_unicode_001` | `3b62754907622e84` | Open |
| 1566 | 1.80× | 114,733 | 63,806 | `zero_run` | `\s\|_\|\W` | `dotnet_alternation_unicode_001` | `2d43f418fb936bfa` | Open |
| 1567 | 1.80× | 114,733 | 63,806 | `literal_dense` | `[^a-zA-Z0-9-:._=\p{L}]` | `go_class_unicode_001` | `63a482af13914250` | Open |
| 1568 | 1.80× | 114,733 | 63,806 | `zero_run` | `[^a-zA-Z0-9-:._=\p{L}]` | `go_class_unicode_001` | `63a482af13914250` | Open |
| 1569 | 1.80× | 114,733 | 63,806 | `literal_dense` | `[^a-zA-Z0-9-_./\p{L}]` | `go_class_unicode_001` | `826d40e42b993688` | Open |
| 1570 | 1.80× | 114,733 | 63,806 | `zero_run` | `[^a-zA-Z0-9-_./\p{L}]` | `go_class_unicode_001` | `826d40e42b993688` | Open |
| 1571 | 1.80× | 114,733 | 63,806 | `literal_dense` | `[^_\pN\pL]` | `go_class_unicode_001` | `4959136dea049e9a` | Open |
| 1572 | 1.80× | 114,733 | 63,806 | `zero_run` | `[^_\pN\pL]` | `go_class_unicode_001` | `4959136dea049e9a` | Open |
| 1573 | 1.80× | 114,733 | 63,806 | `zero_run` | `[^\w-]` | `go_class_unicode_001` | `8d8e75dc547d28ff` | Open |
| 1574 | 1.80× | 114,733 | 63,806 | `zero_run` | `[^\w.]` | `go_class_unicode_001` | `8d98b5dc5485ea44` | Open |
| 1575 | 1.80× | 114,732 | 63,806 | `zero_run` | `(\([\p{IsCyrillic}\W]+\))\|(^[\p{IsCyrillic}\W\d]+\/ )\|([\p{IsCyrillic} \-]+,+)\|([\p{IsCyrillic}]+)` | `dotnet_alternation_unicode_anchored_001` | `1a2f5cbdcc293443` | Open |
| 1576 | 1.80× | 114,732 | 63,806 | `newline_run` | `[^\p{L}\p{N}\s]` | `dotnet_class_unicode_000` | `69c9a674fe03ba1e` | Open |
| 1577 | 1.80× | 114,732 | 63,806 | `space_run` | `[^\p{L}\p{N}\s]` | `dotnet_class_unicode_000` | `69c9a674fe03ba1e` | Open |
| 1578 | 1.80× | 114,732 | 63,806 | `zero_run` | `[^\p{L}\p{N}\s]` | `dotnet_class_unicode_000` | `69c9a674fe03ba1e` | Open |
| 1579 | 1.80× | 114,732 | 63,806 | `zero_run` | `[^\w_]` | `dotnet_class_unicode_000` | `8d5f79dc5455bf09` | Open |
| 1580 | 1.80× | 114,732 | 63,806 | `literal_dense` | `[^\pL\pN_.-]` | `go_class_unicode_001` | `3c7b8c6bb67a9bcd` | Open |
| 1581 | 1.80× | 114,732 | 63,806 | `zero_run` | `[^\pL\pN_.-]` | `go_class_unicode_001` | `3c7b8c6bb67a9bcd` | Open |
| 1582 | 1.80× | 114,731 | 63,806 | `newline_run` | `(?i)(?:\b(?:analysis\|commentary\|final\|assistant\|user)\s+to\s*=\s*(?:functions\.[a-z0-9_-]+\|[a-z_]+)\|\bto\s*=\s*(?:functions\.[a-z0-9_-]+\|analysis\|commentary\|fin` … | `go_alternation_unicode_anchored_004` | `e5f4e9cbb1af0f8c` | Open |
| 1583 | 1.80× | 114,731 | 63,806 | `space_run` | `(?i)(?:\b(?:analysis\|commentary\|final\|assistant\|user)\s+to\s*=\s*(?:functions\.[a-z0-9_-]+\|[a-z_]+)\|\bto\s*=\s*(?:functions\.[a-z0-9_-]+\|analysis\|commentary\|fin` … | `go_alternation_unicode_anchored_004` | `e5f4e9cbb1af0f8c` | Open |
| 1584 | 1.80× | 114,728 | 63,806 | `literal_dense` | `[^a-zA-Z\d_.-]` | `go_class_unicode_001` | `97aa36878340c22f` | Open |
| 1585 | 1.80× | 114,728 | 63,806 | `zero_run` | `[^a-zA-Z\d_.-]` | `go_class_unicode_001` | `97aa36878340c22f` | Open |
| 1586 | 1.80× | 114,728 | 63,806 | `space_run` | `[^ -:<-~\p{L}]` | `go_class_unicode_002` | `f4d0bc8405dd559b` | Open |
| 1587 | 1.80× | 114,728 | 63,806 | `zero_run` | `[^ -:<-~\p{L}]` | `go_class_unicode_002` | `f4d0bc8405dd559b` | Open |
| 1588 | 1.80× | 114,692 | 63,786 | `literal_dense` | `[[:^ascii:]/\\<>:"\|?*]` | `go_class_unicode_001` | `2def76cda7b53012` | Open |
| 1589 | 1.80× | 114,804 | 63,856 | `literal_sparse` | `[^-\w.]` | `go_class_unicode_001` | `3afc99f6ee35af37` | Open |
| 1590 | 1.80× | 114,804 | 63,856 | `literal_sparse` | `[^\w.-_]` | `go_class_unicode_001` | `3b62754907622e84` | Open |
| 1591 | 1.80× | 114,803 | 63,856 | `literal_sparse` | `\s\|_\|\W` | `dotnet_alternation_unicode_001` | `2d43f418fb936bfa` | Open |
| 1592 | 1.80× | 114,803 | 63,856 | `literal_sparse` | `[^\w-]` | `go_class_unicode_001` | `8d8e75dc547d28ff` | Open |
| 1593 | 1.80× | 114,803 | 63,856 | `literal_sparse` | `[^\w.]` | `go_class_unicode_001` | `8d98b5dc5485ea44` | Open |
| 1594 | 1.80× | 114,802 | 63,856 | `literal_sparse` | `[^\p{L}\p{N}\s]` | `dotnet_class_unicode_000` | `69c9a674fe03ba1e` | Open |
| 1595 | 1.80× | 114,802 | 63,856 | `literal_sparse` | `[^\w_]` | `dotnet_class_unicode_000` | `8d5f79dc5455bf09` | Open |
| 1596 | 1.80× | 114,798 | 63,856 | `literal_sparse` | `[^ -:<-~\p{L}]` | `go_class_unicode_002` | `f4d0bc8405dd559b` | Open |
| 1597 | 1.80× | 114,706 | 63,826 | `literal_dense` | `[^-\w.]` | `go_class_unicode_001` | `3afc99f6ee35af37` | Open |
| 1598 | 1.80× | 114,706 | 63,826 | `literal_dense` | `[^\w.-_]` | `go_class_unicode_001` | `3b62754907622e84` | Open |
| 1599 | 1.80× | 114,761 | 63,857 | `literal_sparse` | `[^a-zA-Z0-9-:._=\p{L}]` | `go_class_unicode_001` | `63a482af13914250` | Open |
| 1600 | 1.80× | 114,761 | 63,857 | `literal_sparse` | `[^a-zA-Z0-9-_./\p{L}]` | `go_class_unicode_001` | `826d40e42b993688` | Open |
| 1601 | 1.80× | 114,761 | 63,857 | `literal_sparse` | `[^_\pN\pL]` | `go_class_unicode_001` | `4959136dea049e9a` | Open |
| 1602 | 1.80× | 114,705 | 63,826 | `literal_dense` | `\s\|_\|\W` | `dotnet_alternation_unicode_001` | `2d43f418fb936bfa` | Open |
| 1603 | 1.80× | 114,705 | 63,826 | `literal_dense` | `[^\w-]` | `go_class_unicode_001` | `8d8e75dc547d28ff` | Open |
| 1604 | 1.80× | 114,705 | 63,826 | `literal_dense` | `[^\w.]` | `go_class_unicode_001` | `8d98b5dc5485ea44` | Open |
| 1605 | 1.80× | 114,872 | 63,919 | `literal_sparse` | `(\([\p{IsCyrillic}\W]+\))\|(^[\p{IsCyrillic}\W\d]+\/ )\|([\p{IsCyrillic} \-]+,+)\|([\p{IsCyrillic}]+)` | `dotnet_alternation_unicode_anchored_001` | `1a2f5cbdcc293443` | Open |
| 1606 | 1.80× | 114,760 | 63,857 | `literal_sparse` | `[^\pL\pN_.-]` | `go_class_unicode_001` | `3c7b8c6bb67a9bcd` | Open |
| 1607 | 1.80× | 114,704 | 63,826 | `literal_dense` | `(\([\p{IsCyrillic}\W]+\))\|(^[\p{IsCyrillic}\W\d]+\/ )\|([\p{IsCyrillic} \-]+,+)\|([\p{IsCyrillic}]+)` | `dotnet_alternation_unicode_anchored_001` | `1a2f5cbdcc293443` | Open |
| 1608 | 1.80× | 114,704 | 63,826 | `literal_dense` | `[^\p{L}\p{N}\s]` | `dotnet_class_unicode_000` | `69c9a674fe03ba1e` | Open |
| 1609 | 1.80× | 114,704 | 63,826 | `literal_dense` | `[^\w_]` | `dotnet_class_unicode_000` | `8d5f79dc5455bf09` | Open |
| 1610 | 1.80× | 114,756 | 63,857 | `literal_sparse` | `[^a-zA-Z\d_.-]` | `go_class_unicode_001` | `97aa36878340c22f` | Open |
| 1611 | 1.80× | 114,700 | 63,826 | `literal_dense` | `[^ -:<-~\p{L}]` | `go_class_unicode_002` | `f4d0bc8405dd559b` | Open |
| 1612 | 1.80× | 511,792 | 285,100 | `ascii_prose` | `(?i)hugo\|staticcheck\.conf\|^testenv\.go$` | `go_alternation_unicode_anchored_004` | `54dd93a281ba9ad2` | Open |
| 1613 | 1.79× | 39,748 | 22,160 | `unicode_prose` | `disabled\|pending-disabled` | `go_alternation_ascii_000` | `eff0f99589dd4515` | Open |
| 1614 | 1.79× | 1,380 | 770 | `a_run_4096` | `\\.(<letter>\\w)` | `dotnet_class_unicode_000` | `ed501256ff2e2899` | Open |
| 1615 | 1.79× | 668 | 373 | `pattern_text` | `hr[-_. ]ws` | `dotnet_class_ascii_000` | `5f78a4b65c43a5ff` | Open |
| 1616 | 1.79× | 57,389 | 32,050 | `a_run_4096` | `[\s@=/]` | `dotnet_class_unicode_000` | `aa17603fe49c597c` | Open |
| 1617 | 1.79× | 57,389 | 32,050 | `a_run_4096` | `[\s\\/:?*]` | `go_class_unicode_001` | `4e94beb83a4c6386` | Open |
| 1618 | 1.79× | 57,389 | 32,050 | `a_run_4096` | `[\s~+]` | `go_class_unicode_002` | `fa4b5f4ede94746b` | Open |
| 1619 | 1.79× | 57,381 | 32,050 | `a_run_4096` | `[^A-Za-z0-9_.,:/\@-￿FFFF\n-]` | `go_class_unicode_001` | `d6dbef55502a8646` | Open |
| 1620 | 1.79× | 57,376 | 32,050 | `a_run_4096` | `[[:^ascii:]/\\<>:"\|?*]` | `go_class_unicode_001` | `2def76cda7b53012` | Open |
| 1621 | 1.79× | 57,390 | 32,062 | `a_run_4096` | `[^-\w.]` | `go_class_unicode_001` | `3afc99f6ee35af37` | Open |
| 1622 | 1.79× | 57,390 | 32,062 | `a_run_4096` | `[^\w.-_]` | `go_class_unicode_001` | `3b62754907622e84` | Open |
| 1623 | 1.79× | 57,389 | 32,062 | `a_run_4096` | `\s\|_\|\W` | `dotnet_alternation_unicode_001` | `2d43f418fb936bfa` | Open |
| 1624 | 1.79× | 57,389 | 32,062 | `a_run_4096` | `[^a-zA-Z0-9-:._=\p{L}]` | `go_class_unicode_001` | `63a482af13914250` | Open |
| 1625 | 1.79× | 57,389 | 32,062 | `a_run_4096` | `[^a-zA-Z0-9-_./\p{L}]` | `go_class_unicode_001` | `826d40e42b993688` | Open |
| 1626 | 1.79× | 57,389 | 32,062 | `a_run_4096` | `[^_\pN\pL]` | `go_class_unicode_001` | `4959136dea049e9a` | Open |
| 1627 | 1.79× | 57,389 | 32,062 | `a_run_4096` | `[^\w-]` | `go_class_unicode_001` | `8d8e75dc547d28ff` | Open |
| 1628 | 1.79× | 57,389 | 32,062 | `a_run_4096` | `[^\w.]` | `go_class_unicode_001` | `8d98b5dc5485ea44` | Open |
| 1629 | 1.79× | 57,388 | 32,062 | `a_run_4096` | `(\([\p{IsCyrillic}\W]+\))\|(^[\p{IsCyrillic}\W\d]+\/ )\|([\p{IsCyrillic} \-]+,+)\|([\p{IsCyrillic}]+)` | `dotnet_alternation_unicode_anchored_001` | `1a2f5cbdcc293443` | Open |
| 1630 | 1.79× | 57,388 | 32,062 | `a_run_4096` | `[^\p{L}\p{N}\s]` | `dotnet_class_unicode_000` | `69c9a674fe03ba1e` | Open |
| 1631 | 1.79× | 57,388 | 32,062 | `a_run_4096` | `[^\w_]` | `dotnet_class_unicode_000` | `8d5f79dc5455bf09` | Open |
| 1632 | 1.79× | 57,388 | 32,062 | `a_run_4096` | `[^\pL\pN_.-]` | `go_class_unicode_001` | `3c7b8c6bb67a9bcd` | Open |
| 1633 | 1.79× | 57,384 | 32,062 | `a_run_4096` | `[^a-zA-Z\d_.-]` | `go_class_unicode_001` | `97aa36878340c22f` | Open |
| 1634 | 1.79× | 57,384 | 32,062 | `a_run_4096` | `[^ -:<-~\p{L}]` | `go_class_unicode_002` | `f4d0bc8405dd559b` | Open |
| 1635 | 1.79× | 1,606 | 898 | `ascii_prose` | `^(?<code>.*?)\r?\n\r?\n(?<remarks>.*)$` | `dotnet_repeat_unicode_anchored_000` | `84c793032434d89c` | Open |
| 1636 | 1.79× | 2,731 | 1,528 | `a_run_4096` | `already being monitored` | `go_literal_ascii_001` | `e1b970ad5ae93bff` | Open |
| 1637 | 1.78× | 121,285 | 67,968 | `literal_dense` | `VPCMP(EQ\|GT\|U)?[BWDQ]\|VCMPP[SD]` | `go_alternation_ascii_000` | `aba1fa40571b1404` | Open |
| 1638 | 1.78× | 2,718 | 1,528 | `a_run_4096` | `is not deployed on server` | `go_literal_ascii_001` | `c3a481bfdf109e3a` | Open |
| 1639 | 1.78× | 245 | 138 | `empty` | `PlayEpisode\('(?<id>\d+)(?<season>\d{3})(?<episode>\d{3})'\)` | `dotnet_repeat_unicode_002` | `82a33d447e626935` | Open |
| 1640 | 1.78× | 1,383 | 779 | `a_run_4096` | `\b(?:ERR\|ERROR\|ERRCODE)[_-][A-Z0-9_]{2,}\b` | `go_alternation_ascii_anchored_001` | `14596387b2624af9` | Open |
| 1641 | 1.77× | 895 | 505 | `pattern_text` | `(?i)<(/?\w+/\w+\|/[\w ]+/\|/?(html\|head\|script\|style\|%\|\?)\b)` | `go_alternation_unicode_anchored_003` | `c12331710a9ce734` | Open |
| 1642 | 1.77× | 131,236 | 74,100 | `a_run_65536` | `(?<type>-thumb\|-poster\|-banner\|-fanart\|-clearart\|-discart\|-keyart\|-landscape\|-logo\|-backdrop\|-clearlogo)\.(?:png\|jpe?g)` | `dotnet_alternation_ascii_000` | `b79524782747f3c5` | Open |
| 1643 | 1.77× | 3,402 | 1,923 | `a_run_4096` | `` ['`´] `` | `go_class_unicode_001` | `d2bdfb8c821aadfa` | Open |
| 1644 | 1.77× | 2,703 | 1,528 | `a_run_4096` | `Error: Unable to create SLO` | `go_literal_ascii_000` | `5eb3aeff7c6084a7` | Open |
| 1645 | 1.77× | 1,373 | 777 | `pattern_text` | `^(?<scheme>.*://)?(?<host>[^:]*)(?<port>:[0-9]{1,5})?$` | `dotnet_nested_repeat_unicode_anchored_001` | `86ee4509da39a24f` | Open |
| 1646 | 1.77× | 16,938 | 9,588 | `newline_run` | `\b(?:(?<x264>x264)\|(?<h264>h264)\|(?<xvidhd>XvidHD)\|(?<xvid>Xvid)\|(?<divx>divx))\b` | `dotnet_alternation_ascii_anchored_000` | `0a2ecea4c04dd495` | Open |
| 1647 | 1.77× | 16,938 | 9,588 | `space_run` | `\b(?:(?<x264>x264)\|(?<h264>h264)\|(?<xvidhd>XvidHD)\|(?<xvid>Xvid)\|(?<divx>divx))\b` | `dotnet_alternation_ascii_anchored_000` | `0a2ecea4c04dd495` | Open |
| 1648 | 1.77× | 16,938 | 9,588 | `zero_run` | `\b(?:(?<x264>x264)\|(?<h264>h264)\|(?<xvidhd>XvidHD)\|(?<xvid>Xvid)\|(?<divx>divx))\b` | `dotnet_alternation_ascii_anchored_000` | `0a2ecea4c04dd495` | Open |
| 1649 | 1.77× | 1,376 | 779 | `a_run_4096` | `(?i)<(script\|/script\|!--)` | `go_alternation_unicode_001` | `8651c3f0c0582f79` | Open |
| 1650 | 1.77× | 6,333 | 3,587 | `newline_run` | `[\+\{\\\[\\|\(\)\.\^\$]` | `dotnet_class_ascii_000` | `431dc96f9e1e3e37` | Open |
| 1651 | 1.77× | 6,333 | 3,587 | `space_run` | `[\+\{\\\[\\|\(\)\.\^\$]` | `dotnet_class_ascii_000` | `431dc96f9e1e3e37` | Open |
| 1652 | 1.77× | 6,333 | 3,587 | `zero_run` | `[\+\{\\\[\\|\(\)\.\^\$]` | `dotnet_class_ascii_000` | `431dc96f9e1e3e37` | Open |
| 1653 | 1.76× | 1,309 | 742 | `pattern_text` | `(?:^\|[-._ ])(p027\|p0801\|\d{2,3}E-?\d{2}S)[-._ ]` | `dotnet_alternation_unicode_anchored_001` | `2eaf3352b5487dbf` | Open |
| 1654 | 1.76× | 57,508 | 32,628 | `alternating` | `(?<type>-thumb\|-poster\|-banner\|-fanart\|-clearart\|-discart\|-keyart\|-landscape\|-logo\|-backdrop\|-clearlogo)\.(?:png\|jpe?g)` | `dotnet_alternation_ascii_000` | `b79524782747f3c5` | Open |
| 1655 | 1.76× | 6,730 | 3,823 | `a_run_4096` | `\b(?:Legendado\|Leg\|Dublado\|Dub\|[AÁ]udio)\b` | `dotnet_alternation_unicode_anchored_001` | `e5d41db3cafdd14a` | Open |
| 1656 | 1.76× | 2,686 | 1,528 | `a_run_4096` | `lines elided \(caveman\)` | `go_literal_ascii_000` | `01495155c73b0dad` | Open |
| 1657 | 1.76× | 1,585 | 902 | `pattern_text` | `(\w+)\.(?:append\|add\|push\|insert)\s*\(` | `go_alternation_unicode_000` | `77152856e20e69f3` | Open |
| 1658 | 1.76× | 615,388 | 350,605 | `unicode_prose` | `^(?i)false\|true\|on$` | `go_alternation_unicode_anchored_004` | `995a37ce1d9f7bc4` | Open |
| 1659 | 1.76× | 38,564 | 21,972 | `ascii_prose` | `(?<type>-thumb\|-poster\|-banner\|-fanart\|-clearart\|-discart\|-keyart\|-landscape\|-logo\|-backdrop\|-clearlogo)\.(?:png\|jpe?g)` | `dotnet_alternation_ascii_000` | `b79524782747f3c5` | Open |
| 1660 | 1.75× | 242 | 138 | `empty` | `mountpoint="(?<mountpoint>[^"]+)"` | `dotnet_repeat_unicode_003` | `bbd6a1a34414de53` | Open |
| 1661 | 1.75× | 242 | 138 | `empty` | `OPENSSLDIR:\s*"([^"]+)"` | `dotnet_repeat_unicode_005` | `d42b199c6873e7f9` | Open |
| 1662 | 1.75× | 242 | 138 | `empty` | `"SynoToken"\s?\:\s?"(?<token>[^"]+)"` | `dotnet_repeat_unicode_006` | `2032205c1e330cbd` | Open |
| 1663 | 1.75× | 5,176 | 2,952 | `a_run_256` | `` (?m)(?:[ @("`]\|^) `` | `go_alternation_ascii_anchored_001` | `b7f90570c6866fd2` | Open |
| 1664 | 1.75× | 2,671 | 1,528 | `a_run_4096` | `in an environment group` | `go_literal_ascii_001` | `f242c184b99d4623` | Open |
| 1665 | 1.75× | 2,670 | 1,528 | `a_run_4096` | `requires Dataverse to be` | `go_literal_ascii_000` | `14d6705f4ce58cb6` | Open |
| 1666 | 1.75× | 2,670 | 1,528 | `a_run_4096` | `doesn't have managed` | `go_literal_ascii_001` | `e0168a604794eed4` | Open |
| 1667 | 1.75× | 16,732 | 9,588 | `literal_dense` | `(?<type>-thumb\|-poster\|-banner\|-fanart\|-clearart\|-discart\|-keyart\|-landscape\|-logo\|-backdrop\|-clearlogo)\.(?:png\|jpe?g)` | `dotnet_alternation_ascii_000` | `b79524782747f3c5` | Open |
| 1668 | 1.74× | 1,340 | 768 | `pattern_text` | `([\/\\])\{[\w\d-]+\}([\/\\])?` | `dotnet_repeat_unicode_000` | `550efdf9d5a60539` | Open |
| 1669 | 1.74× | 1,999 | 1,146 | `pattern_text` | `^((?<file>.*)\((?<line>\d*)(,(?<column>\d*))?\)\s){0,}(?<level>\w+)\sCS(?<number>\d*):\s(?<message>.*)` | `dotnet_nested_repeat_unicode_anchored_001` | `18af00904fa95a4a` | Open |
| 1670 | 1.74× | 1,076 | 617 | `pattern_text` | `(?<license>//\s+Copyright \(C\) \d{4}, The Duplicati Team.+(?:copyright notice and this permission notice).+IN THE SOFTWARE\.)` | `dotnet_repeat_unicode_000` | `0e484d19f7ffe928` | Open |
| 1671 | 1.74× | 917 | 526 | `pattern_text` | `(\d{4}) *\/ *(\d{4})` | `dotnet_repeat_unicode_000` | `72d2982541a0518c` | Open |
| 1672 | 1.74× | 39,076 | 22,438 | `unicode_prose` | `(?<type>-thumb\|-poster\|-banner\|-fanart\|-clearart\|-discart\|-keyart\|-landscape\|-logo\|-backdrop\|-clearlogo)\.(?:png\|jpe?g)` | `dotnet_alternation_ascii_000` | `b79524782747f3c5` | Open |
| 1673 | 1.74× | 2,661 | 1,528 | `a_run_4096` | `Missing required argument` | `go_literal_ascii_001` | `c9808ca3520ba7af` | Open |
| 1674 | 1.74× | 240 | 138 | `empty` | `\%OPTION\:(?<name>[^\%]+)\%` | `dotnet_repeat_unicode_003` | `e4cfaba680d42a9f` | Open |
| 1675 | 1.74× | 1,716 | 988 | `pattern_text` | `(.*?)/galleries/(?<galleryName>[^/]+)/inVMAccessControlProfiles/(?<profileName>[^/]+)` | `dotnet_repeat_unicode_000` | `0ef87bf411c8daa7` | Open |
| 1676 | 1.74× | 1,547 | 891 | `ascii_prose` | `^((?<file>.*)\((?<line>\d*)(,(?<column>\d*))?\)\s){0,}(?<level>\w+)\sCS(?<number>\d*):\s(?<message>.*)` | `dotnet_nested_repeat_unicode_anchored_001` | `18af00904fa95a4a` | Open |
| 1677 | 1.73× | 9,971 | 5,763 | `ascii_prose` | `\bno\s+(?:argument\|parameter\|param\|filter\|identifier\|id)\b[^.\n]*\bprovided\b` | `go_alternation_unicode_anchored_002` | `79a80971cfc654f8` | Open |
| 1678 | 1.73× | 768 | 444 | `pattern_text` | `(?:0\.0\.0\.0\|\[::\]\|127\.0\.0\.1):(\d+)->` | `go_alternation_unicode_002` | `80a9f34e33f9d52b` | Open |
| 1679 | 1.73× | 1,050 | 608 | `pattern_text` | `<p>\s*<strong>Full Changelog</strong>\s*:` | `dotnet_repeat_unicode_005` | `bd28a6aaf8e91827` | Open |
| 1680 | 1.73× | 46,416 | 26,883 | `a_run_65536` | `[\u0060\u00B4\u2018\u2019]` | `dotnet_class_unicode_000` | `24a515f55fc63aac` | Open |
| 1681 | 1.73× | 16,548 | 9,588 | `newline_run` | `(?<type>-thumb\|-poster\|-banner\|-fanart\|-clearart\|-discart\|-keyart\|-landscape\|-logo\|-backdrop\|-clearlogo)\.(?:png\|jpe?g)` | `dotnet_alternation_ascii_000` | `b79524782747f3c5` | Open |
| 1682 | 1.73× | 16,548 | 9,588 | `space_run` | `(?<type>-thumb\|-poster\|-banner\|-fanart\|-clearart\|-discart\|-keyart\|-landscape\|-logo\|-backdrop\|-clearlogo)\.(?:png\|jpe?g)` | `dotnet_alternation_ascii_000` | `b79524782747f3c5` | Open |
| 1683 | 1.73× | 16,548 | 9,588 | `zero_run` | `(?<type>-thumb\|-poster\|-banner\|-fanart\|-clearart\|-discart\|-keyart\|-landscape\|-logo\|-backdrop\|-clearlogo)\.(?:png\|jpe?g)` | `dotnet_alternation_ascii_000` | `b79524782747f3c5` | Open |
| 1684 | 1.72× | 238 | 138 | `empty` | `(?i)(pass(word\|phrase\|code)?\|pin)` | `go_alternation_unicode_000` | `c1ec70e12bcb845b` | Open |
| 1685 | 1.72× | 238 | 138 | `empty` | `(?i)(user(name)?\|login)` | `go_alternation_unicode_000` | `7056ba48cf174518` | Open |
| 1686 | 1.72× | 16,698 | 9,702 | `literal_sparse` | `(?<type>-thumb\|-poster\|-banner\|-fanart\|-clearart\|-discart\|-keyart\|-landscape\|-logo\|-backdrop\|-clearlogo)\.(?:png\|jpe?g)` | `dotnet_alternation_ascii_000` | `b79524782747f3c5` | Open |
| 1687 | 1.72× | 13,524 | 7,872 | `literal_sparse` | `\b(?:Legendado\|Leg\|Dublado\|Dub\|[AÁ]udio)\b` | `dotnet_alternation_unicode_anchored_001` | `e5d41db3cafdd14a` | Open |
| 1688 | 1.72× | 20,431 | 11,907 | `alternating` | `[\u0060\u00B4\u2018\u2019]` | `dotnet_class_unicode_000` | `24a515f55fc63aac` | Open |
| 1689 | 1.71× | 6,143 | 3,585 | `literal_dense` | `[\u0060\u00B4\u2018\u2019]` | `dotnet_class_unicode_000` | `24a515f55fc63aac` | Open |
| 1690 | 1.71× | 1,660 | 970 | `pattern_text` | `(.*?)/subscriptions/(?<subscriptionid>\S+)/resourcegroups/(.*?)` | `dotnet_repeat_unicode_000` | `651ce99618f4f405` | Open |
| 1691 | 1.71× | 8,522 | 4,980 | `a_run_4096` | `\b(?:(?<x264>x264)\|(?<h264>h264)\|(?<xvidhd>XvidHD)\|(?<xvid>Xvid)\|(?<divx>divx))\b` | `dotnet_alternation_ascii_anchored_000` | `0a2ecea4c04dd495` | Open |
| 1692 | 1.71× | 72,494 | 42,385 | `ascii_prose` | `(?<role>system\|assistant\|user\|function\|developer):\s+` | `dotnet_alternation_unicode_000` | `ffc0e007a13d2b5b` | Open |
| 1693 | 1.70× | 13,738 | 8,059 | `ascii_prose` | `[\u0060\u00B4\u2018\u2019]` | `dotnet_class_unicode_000` | `24a515f55fc63aac` | Open |
| 1694 | 1.70× | 253,285 | 149,118 | `ascii_prose` | `(.+)\b\d{4}(\.\d{2}\.\d{2})?\b` | `dotnet_nested_repeat_unicode_anchored_000` | `26ff791837ea00a9` | Open |
| 1695 | 1.70× | 377,608 | 222,526 | `alternating` | `(.+)\b\d{4}(\.\d{2}\.\d{2})?\b` | `dotnet_nested_repeat_unicode_anchored_000` | `26ff791837ea00a9` | Open |
| 1696 | 1.70× | 862,285 | 508,210 | `a_run_65536` | `[^a-zA-Zа-яА-ЯёЁ0-9]+` | `dotnet_repeat_unicode_006` | `a3948a401eb040d4` | Open |
| 1697 | 1.70× | 862,285 | 508,210 | `a_run_65536` | `[\.\s\(\)\[\]]+` | `dotnet_repeat_unicode_006` | `37e379b2f778e280` | Open |
| 1698 | 1.70× | 862,285 | 508,210 | `a_run_65536` | `[-\.\(\)\s]+` | `dotnet_repeat_unicode_006` | `ae963615d6ca5ea5` | Open |
| 1699 | 1.70× | 862,285 | 508,210 | `a_run_65536` | `[^\u0000-\u007F]+` | `dotnet_repeat_unicode_006` | `aa497172bbbfeea0` | Open |
| 1700 | 1.70× | 862,285 | 508,210 | `a_run_65536` | `[^\u0001-\u00FF]+` | `dotnet_repeat_unicode_006` | `c51c321d2f3e9bd0` | Open |
| 1701 | 1.70× | 862,285 | 508,222 | `a_run_65536` | `\p{Pd}+` | `dotnet_repeat_unicode_006` | `46b0384d5ad4c31a` | Open |
| 1702 | 1.70× | 377,544 | 222,526 | `alternating` | `(?i)(\b(ERROR\|ERR\|FATAL\|PANIC\|EXCEPTION\|TRACEBACK\|FAIL\|FAILED\|FAILURE\|WARN\|WARNING)\b\|[A-Za-z]+Error\b\|[A-Za-z]+Exception\b\|^\s+at\s\|^\s+File "\|\.go:\d+\|:\d+:\d` … | `go_alternation_unicode_anchored_000` | `d1f4f4ae997d344d` | Open |
| 1703 | 1.70× | 252,916 | 149,118 | `ascii_prose` | `(?i)(\b(ERROR\|ERR\|FATAL\|PANIC\|EXCEPTION\|TRACEBACK\|FAIL\|FAILED\|FAILURE\|WARN\|WARNING)\b\|[A-Za-z]+Error\b\|[A-Za-z]+Exception\b\|^\s+at\s\|^\s+File "\|\.go:\d+\|:\d+:\d` … | `go_alternation_unicode_anchored_000` | `d1f4f4ae997d344d` | Open |
| 1704 | 1.70× | 234 | 138 | `empty` | `\b(?:720p\|1080p\|2160p\|4K)\b` | `dotnet_alternation_ascii_anchored_000` | `e2362ffa6827b2f5` | Open |
| 1705 | 1.70× | 377,293 | 222,514 | `alternating` | `[^\u0000-\u007F]+` | `dotnet_repeat_unicode_006` | `aa497172bbbfeea0` | Open |
| 1706 | 1.70× | 377,293 | 222,514 | `alternating` | `[^\u0001-\u00FF]+` | `dotnet_repeat_unicode_006` | `c51c321d2f3e9bd0` | Open |
| 1707 | 1.70× | 108,127 | 63,786 | `literal_dense` | `[\.\s\(\)\[\]]+` | `dotnet_repeat_unicode_006` | `37e379b2f778e280` | Open |
| 1708 | 1.70× | 108,127 | 63,786 | `literal_dense` | `[-\.\(\)\s]+` | `dotnet_repeat_unicode_006` | `ae963615d6ca5ea5` | Open |
| 1709 | 1.70× | 108,127 | 63,786 | `literal_dense` | `[^\u0000-\u007F]+` | `dotnet_repeat_unicode_006` | `aa497172bbbfeea0` | Open |
| 1710 | 1.70× | 108,127 | 63,786 | `literal_dense` | `[^\u0001-\u00FF]+` | `dotnet_repeat_unicode_006` | `c51c321d2f3e9bd0` | Open |
| 1711 | 1.69× | 252,677 | 149,106 | `ascii_prose` | `[^\u0000-\u007F]+` | `dotnet_repeat_unicode_006` | `aa497172bbbfeea0` | Open |
| 1712 | 1.69× | 252,677 | 149,106 | `ascii_prose` | `[^\u0001-\u00FF]+` | `dotnet_repeat_unicode_006` | `c51c321d2f3e9bd0` | Open |
| 1713 | 1.69× | 252,677 | 149,118 | `ascii_prose` | `\p{Pd}+` | `dotnet_repeat_unicode_006` | `46b0384d5ad4c31a` | Open |
| 1714 | 1.69× | 108,013 | 63,817 | `literal_sparse` | `\b([a-f0-9]+)\b` | `dotnet_repeat_ascii_anchored_001` | `1772fb249470fa29` | Open |
| 1715 | 1.69× | 107,943 | 63,832 | `literal_sparse` | `[\.\s\(\)\[\]]+` | `dotnet_repeat_unicode_006` | `37e379b2f778e280` | Open |
| 1716 | 1.69× | 107,943 | 63,832 | `literal_sparse` | `[-\.\(\)\s]+` | `dotnet_repeat_unicode_006` | `ae963615d6ca5ea5` | Open |
| 1717 | 1.69× | 107,943 | 63,832 | `literal_sparse` | `[^\u0000-\u007F]+` | `dotnet_repeat_unicode_006` | `aa497172bbbfeea0` | Open |
| 1718 | 1.69× | 107,943 | 63,832 | `literal_sparse` | `[^\u0001-\u00FF]+` | `dotnet_repeat_unicode_006` | `c51c321d2f3e9bd0` | Open |
| 1719 | 1.69× | 107,853 | 63,794 | `literal_dense` | `[^a-zA-Zа-яА-ЯёЁ0-9]+` | `dotnet_repeat_unicode_006` | `a3948a401eb040d4` | Open |
| 1720 | 1.69× | 107,853 | 63,794 | `zero_run` | `[^a-zA-Zа-яА-ЯёЁ0-9]+` | `dotnet_repeat_unicode_006` | `a3948a401eb040d4` | Open |
| 1721 | 1.69× | 107,853 | 63,794 | `zero_run` | `[\.\s\(\)\[\]]+` | `dotnet_repeat_unicode_006` | `37e379b2f778e280` | Open |
| 1722 | 1.69× | 107,853 | 63,794 | `zero_run` | `[-\.\(\)\s]+` | `dotnet_repeat_unicode_006` | `ae963615d6ca5ea5` | Open |
| 1723 | 1.69× | 107,853 | 63,794 | `newline_run` | `[^\u0000-\u007F]+` | `dotnet_repeat_unicode_006` | `aa497172bbbfeea0` | Open |
| 1724 | 1.69× | 107,853 | 63,794 | `space_run` | `[^\u0000-\u007F]+` | `dotnet_repeat_unicode_006` | `aa497172bbbfeea0` | Open |
| 1725 | 1.69× | 107,853 | 63,794 | `zero_run` | `[^\u0000-\u007F]+` | `dotnet_repeat_unicode_006` | `aa497172bbbfeea0` | Open |
| 1726 | 1.69× | 107,853 | 63,794 | `newline_run` | `[^\u0001-\u00FF]+` | `dotnet_repeat_unicode_006` | `c51c321d2f3e9bd0` | Open |
| 1727 | 1.69× | 107,853 | 63,794 | `space_run` | `[^\u0001-\u00FF]+` | `dotnet_repeat_unicode_006` | `c51c321d2f3e9bd0` | Open |
| 1728 | 1.69× | 107,853 | 63,794 | `zero_run` | `[^\u0001-\u00FF]+` | `dotnet_repeat_unicode_006` | `c51c321d2f3e9bd0` | Open |
| 1729 | 1.69× | 107,889 | 63,817 | `literal_sparse` | `[^a-zA-Zа-яА-ЯёЁ0-9]+` | `dotnet_repeat_unicode_006` | `a3948a401eb040d4` | Open |
| 1730 | 1.69× | 107,847 | 63,794 | `newline_run` | `\b([a-f0-9]+)\b` | `dotnet_repeat_ascii_anchored_001` | `1772fb249470fa29` | Open |
| 1731 | 1.69× | 107,847 | 63,794 | `space_run` | `\b([a-f0-9]+)\b` | `dotnet_repeat_ascii_anchored_001` | `1772fb249470fa29` | Open |
| 1732 | 1.69× | 107,853 | 63,806 | `newline_run` | `\p{L}+` | `dotnet_repeat_unicode_006` | `3f8528b0cfaa184e` | Open |
| 1733 | 1.69× | 107,853 | 63,806 | `space_run` | `\p{L}+` | `dotnet_repeat_unicode_006` | `3f8528b0cfaa184e` | Open |
| 1734 | 1.69× | 107,853 | 63,806 | `zero_run` | `\p{L}+` | `dotnet_repeat_unicode_006` | `3f8528b0cfaa184e` | Open |
| 1735 | 1.69× | 107,853 | 63,806 | `literal_dense` | `\p{Pd}+` | `dotnet_repeat_unicode_006` | `46b0384d5ad4c31a` | Open |
| 1736 | 1.69× | 107,853 | 63,806 | `newline_run` | `\p{Pd}+` | `dotnet_repeat_unicode_006` | `46b0384d5ad4c31a` | Open |
| 1737 | 1.69× | 107,853 | 63,806 | `space_run` | `\p{Pd}+` | `dotnet_repeat_unicode_006` | `46b0384d5ad4c31a` | Open |
| 1738 | 1.69× | 107,853 | 63,806 | `zero_run` | `\p{Pd}+` | `dotnet_repeat_unicode_006` | `46b0384d5ad4c31a` | Open |
| 1739 | 1.69× | 107,889 | 63,857 | `literal_sparse` | `\p{Pd}+` | `dotnet_repeat_unicode_006` | `46b0384d5ad4c31a` | Open |
| 1740 | 1.69× | 6,077 | 3,598 | `literal_sparse` | `[\u0060\u00B4\u2018\u2019]` | `dotnet_class_unicode_000` | `24a515f55fc63aac` | Open |
| 1741 | 1.69× | 716 | 424 | `pattern_text` | `([^\\]),` | `go_class_unicode_000` | `7bbf9cd4db1d2e94` | Open |
| 1742 | 1.69× | 37,600 | 22,269 | `unicode_prose` | `(?i)\b((rus\.eng\|ita\.eng))\b` | `go_alternation_unicode_anchored_002` | `ba93102837455df6` | Open |
| 1743 | 1.68× | 1,019 | 605 | `pattern_text` | `([0-9A-F]+)(?:\.\.([0-9A-F]+))?\s*;\s*(\w+)\s*#.*` | `dotnet_nested_repeat_unicode_000` | `d4961b0d61607c26` | Open |
| 1744 | 1.68× | 1,019 | 605 | `pattern_text` | `([0-9A-F]+)(?:\.\.([0-9A-F]+))?\s+;\s+(\w+)\s+#.*` | `dotnet_nested_repeat_unicode_000` | `e951efa1ff1ef703` | Open |
| 1745 | 1.68× | 1,509 | 896 | `unicode_prose` | `^((?<file>.*)\((?<line>\d*)(,(?<column>\d*))?\)\s){0,}(?<level>\w+)\sCS(?<number>\d*):\s(?<message>.*)` | `dotnet_nested_repeat_unicode_anchored_001` | `18af00904fa95a4a` | Open |
| 1746 | 1.68× | 37,483 | 22,260 | `unicode_prose` | `(?i)\b(?:is\|type):(?:pr\|pull-?request)\b` | `go_alternation_unicode_anchored_003` | `5ebf1ac775da4d7c` | Open |
| 1747 | 1.68× | 53,965 | 32,050 | `a_run_4096` | `[^a-zA-Zа-яА-ЯёЁ0-9]+` | `dotnet_repeat_unicode_006` | `a3948a401eb040d4` | Open |
| 1748 | 1.68× | 53,965 | 32,050 | `a_run_4096` | `[\.\s\(\)\[\]]+` | `dotnet_repeat_unicode_006` | `37e379b2f778e280` | Open |
| 1749 | 1.68× | 53,965 | 32,050 | `a_run_4096` | `[-\.\(\)\s]+` | `dotnet_repeat_unicode_006` | `ae963615d6ca5ea5` | Open |
| 1750 | 1.68× | 53,965 | 32,050 | `a_run_4096` | `[^\u0000-\u007F]+` | `dotnet_repeat_unicode_006` | `aa497172bbbfeea0` | Open |
| 1751 | 1.68× | 53,965 | 32,050 | `a_run_4096` | `[^\u0001-\u00FF]+` | `dotnet_repeat_unicode_006` | `c51c321d2f3e9bd0` | Open |
| 1752 | 1.68× | 53,965 | 32,062 | `a_run_4096` | `\p{Pd}+` | `dotnet_repeat_unicode_006` | `46b0384d5ad4c31a` | Open |
| 1753 | 1.68× | 8,356 | 4,980 | `a_run_4096` | `(?<type>-thumb\|-poster\|-banner\|-fanart\|-clearart\|-discart\|-keyart\|-landscape\|-logo\|-backdrop\|-clearlogo)\.(?:png\|jpe?g)` | `dotnet_alternation_ascii_000` | `b79524782747f3c5` | Open |
| 1754 | 1.68× | 2,102 | 1,253 | `pattern_text` | `(?<license>#region Disclaimer / License(?<licensebody>.+(?:Free Software Foundation)[^#]+)#endregion)` | `dotnet_repeat_unicode_000` | `2fb3ca5dfacc75e2` | Open |
| 1755 | 1.68× | 373,222 | 222,528 | `alternating` | `^(?<title>.+?)[-_. ]+(?<airday>[1-2]\d\|3[01]\|[1-9])(?:th\|st\|rd)[-_. ](?<shortairmonth>jan\|feb\|mar\|apr\|may\|jun\|jul\|aug\|sep\|oct\|nov\|dec)[-_. ](?<airyear>19[4-9]\d` … | `dotnet_alternation_unicode_anchored_000` | `67f606e18f5e1d83` | Open |
| 1756 | 1.68× | 6,015 | 3,587 | `newline_run` | `[\u0060\u00B4\u2018\u2019]` | `dotnet_class_unicode_000` | `24a515f55fc63aac` | Open |
| 1757 | 1.68× | 6,015 | 3,587 | `space_run` | `[\u0060\u00B4\u2018\u2019]` | `dotnet_class_unicode_000` | `24a515f55fc63aac` | Open |
| 1758 | 1.68× | 6,015 | 3,587 | `zero_run` | `[\u0060\u00B4\u2018\u2019]` | `dotnet_class_unicode_000` | `24a515f55fc63aac` | Open |
| 1759 | 1.68× | 852,010 | 508,210 | `a_run_65536` | `[^0-9a-fA-F]` | `dotnet_class_unicode_000` | `3006bc9df97aaf21` | Open |
| 1760 | 1.68× | 852,010 | 508,210 | `a_run_65536` | `[^0-9a-zA-Z\-_.]` | `dotnet_class_unicode_000` | `1f766f37b63b63ab` | Open |
| 1761 | 1.68× | 852,010 | 508,210 | `a_run_65536` | `[^0-9A-Za-z_]` | `dotnet_class_unicode_000` | `b54b0209ab5af932` | Open |
| 1762 | 1.68× | 852,010 | 508,210 | `a_run_65536` | `[^a-z ]` | `dotnet_class_unicode_000` | `397ecaaea3eaf38b` | Open |
| 1763 | 1.68× | 852,010 | 508,210 | `a_run_65536` | `[^A-Za-z0-9_.]` | `dotnet_class_unicode_000` | `67e5df8323aa12f6` | Open |
| 1764 | 1.68× | 852,010 | 508,210 | `a_run_65536` | `[^A-Za-z0-9_]` | `dotnet_class_unicode_000` | `78cc62c28223fa92` | Open |
| 1765 | 1.68× | 852,010 | 508,210 | `a_run_65536` | `` [^0-9a-zA-Z_`] `` | `go_class_unicode_001` | `34d4f630e94ef194` | Open |
| 1766 | 1.68× | 852,010 | 508,210 | `a_run_65536` | `` [^0-9a-zA-Z_:@#${}`] `` | `go_class_unicode_001` | `a7cb8987f109d00d` | Open |
| 1767 | 1.68× | 852,010 | 508,210 | `a_run_65536` | `[^-a-z0-9.]` | `go_class_unicode_001` | `b239e0e185e5f068` | Open |
| 1768 | 1.68× | 852,010 | 508,210 | `a_run_65536` | `[^-_.a-z0-9A-Z]` | `go_class_unicode_001` | `9748a2cfdc026a7b` | Open |
| 1769 | 1.68× | 852,010 | 508,210 | `a_run_65536` | `[^a-zA-Z0-9-\.]` | `go_class_unicode_001` | `1174856b7c1a5732` | Open |
| 1770 | 1.68× | 852,010 | 508,210 | `a_run_65536` | `[^a-zA-Z0-9._-]` | `go_class_unicode_001` | `15aa2a54adb36edf` | Open |
| 1771 | 1.68× | 852,010 | 508,210 | `a_run_65536` | `[^a-zA-Z0-9-]` | `go_class_unicode_001` | `24f81cb230cda5e4` | Open |
| 1772 | 1.68× | 852,010 | 508,210 | `a_run_65536` | `[^A-Za-z0-9._-]` | `go_class_unicode_001` | `75949c69d6af99df` | Open |
| 1773 | 1.68× | 852,010 | 508,210 | `a_run_65536` | `[^A-Za-z0-9_:\-]` | `go_class_unicode_001` | `7880e14dcca4e397` | Open |
| 1774 | 1.68× | 852,010 | 508,210 | `a_run_65536` | `[^-._a-zA-Z0-9]` | `go_class_unicode_001` | `c2b707cd4239e7dd` | Open |
| 1775 | 1.68× | 852,010 | 508,210 | `a_run_65536` | `[^a-zA-z0-9\-_\.]` | `go_class_unicode_001` | `c7c115701e1f2603` | Open |
| 1776 | 1.68× | 852,010 | 508,210 | `a_run_65536` | `[^a-zA-Z0-9+=,.@_-]` | `go_class_unicode_001` | `e42c47f79203529f` | Open |
| 1777 | 1.68× | 852,010 | 508,210 | `a_run_65536` | `[^a-zA-Z_\-0-9\.;=]` | `go_class_unicode_001` | `8f7d5279280f89b5` | Open |
| 1778 | 1.68× | 852,010 | 508,210 | `a_run_65536` | `[^0-9A-Fa-f]` | `go_class_unicode_002` | `e747efc9c8adfa61` | Open |
| 1779 | 1.68× | 852,010 | 508,210 | `a_run_65536` | `[^.a-zA-Z0-9_-]` | `go_class_unicode_002` | `e881f0a0c7da14e3` | Open |
| 1780 | 1.68× | 851,997 | 508,210 | `a_run_65536` | `[\u0000-\u0008\u000A-\u001F\u0100-\uFFFF]` | `dotnet_class_unicode_000` | `b094722d3023f481` | Open |
| 1781 | 1.68× | 851,997 | 508,210 | `a_run_65536` | `[^\x09\x0A\x0D\u0020-\uD7FF\uE000-\uFFFD]` | `dotnet_class_unicode_000` | `cfced97f146c237d` | Open |
| 1782 | 1.68× | 852,013 | 508,222 | `a_run_65536` | `[^(\w/.)]` | `go_class_unicode_000` | `067d2c2436983bb2` | Open |
| 1783 | 1.68× | 852,013 | 508,222 | `a_run_65536` | `[^\w@%+=:,./-]` | `go_class_unicode_001` | `a963827a8ee9bcb9` | Open |
| 1784 | 1.68× | 3,921 | 2,340 | `a_run_256` | `^[A-Za-z0-9][A-Za-z0-9._-]*(/[A-Za-z0-9][A-Za-z0-9._-]*)*$` | `go_nested_repeat_ascii_anchored_000` | `d296d4e4f8116f91` | Open |
| 1785 | 1.68× | 372,765 | 222,514 | `alternating` | `[\u0000-\u0008\u000A-\u001F\u0100-\uFFFF]` | `dotnet_class_unicode_000` | `b094722d3023f481` | Open |
| 1786 | 1.68× | 372,765 | 222,514 | `alternating` | `[^\x09\x0A\x0D\u0020-\uD7FF\uE000-\uFFFD]` | `dotnet_class_unicode_000` | `cfced97f146c237d` | Open |
| 1787 | 1.67× | 2,745 | 1,639 | `a_run_4096` | `#define V8_BUILD_NUMBER (\d+)` | `dotnet_repeat_unicode_003` | `ed4827d0f9e2d0da` | Open |
| 1788 | 1.67× | 249,629 | 149,106 | `ascii_prose` | `[^\x09\x0A\x0D\u0020-\uD7FF\uE000-\uFFFD]` | `dotnet_class_unicode_000` | `cfced97f146c237d` | Open |
| 1789 | 1.67× | 106,603 | 63,832 | `literal_sparse` | `[^a-z ]` | `dotnet_class_unicode_000` | `397ecaaea3eaf38b` | Open |
| 1790 | 1.67× | 106,538 | 63,794 | `literal_dense` | `[^0-9a-fA-F]` | `dotnet_class_unicode_000` | `3006bc9df97aaf21` | Open |
| 1791 | 1.67× | 106,538 | 63,794 | `zero_run` | `[^0-9a-fA-F]` | `dotnet_class_unicode_000` | `3006bc9df97aaf21` | Open |
| 1792 | 1.67× | 106,538 | 63,794 | `literal_dense` | `[^0-9a-zA-Z\-_.]` | `dotnet_class_unicode_000` | `1f766f37b63b63ab` | Open |
| 1793 | 1.67× | 106,538 | 63,794 | `zero_run` | `[^0-9a-zA-Z\-_.]` | `dotnet_class_unicode_000` | `1f766f37b63b63ab` | Open |
| 1794 | 1.67× | 106,538 | 63,794 | `literal_dense` | `[^0-9A-Za-z_]` | `dotnet_class_unicode_000` | `b54b0209ab5af932` | Open |
| 1795 | 1.67× | 106,538 | 63,794 | `zero_run` | `[^0-9A-Za-z_]` | `dotnet_class_unicode_000` | `b54b0209ab5af932` | Open |
| 1796 | 1.67× | 106,538 | 63,794 | `space_run` | `[^a-z ]` | `dotnet_class_unicode_000` | `397ecaaea3eaf38b` | Open |
| 1797 | 1.67× | 106,538 | 63,794 | `literal_dense` | `[^A-Za-z0-9_.]` | `dotnet_class_unicode_000` | `67e5df8323aa12f6` | Open |
| 1798 | 1.67× | 106,538 | 63,794 | `zero_run` | `[^A-Za-z0-9_.]` | `dotnet_class_unicode_000` | `67e5df8323aa12f6` | Open |
| 1799 | 1.67× | 106,538 | 63,794 | `literal_dense` | `[^A-Za-z0-9_]` | `dotnet_class_unicode_000` | `78cc62c28223fa92` | Open |
| 1800 | 1.67× | 106,538 | 63,794 | `zero_run` | `[^A-Za-z0-9_]` | `dotnet_class_unicode_000` | `78cc62c28223fa92` | Open |
| 1801 | 1.67× | 106,538 | 63,794 | `literal_dense` | `` [^0-9a-zA-Z_`] `` | `go_class_unicode_001` | `34d4f630e94ef194` | Open |
| 1802 | 1.67× | 106,538 | 63,794 | `zero_run` | `` [^0-9a-zA-Z_`] `` | `go_class_unicode_001` | `34d4f630e94ef194` | Open |
| 1803 | 1.67× | 106,538 | 63,794 | `literal_dense` | `` [^0-9a-zA-Z_:@#${}`] `` | `go_class_unicode_001` | `a7cb8987f109d00d` | Open |
| 1804 | 1.67× | 106,538 | 63,794 | `zero_run` | `` [^0-9a-zA-Z_:@#${}`] `` | `go_class_unicode_001` | `a7cb8987f109d00d` | Open |
| 1805 | 1.67× | 106,538 | 63,794 | `literal_dense` | `[^A-Z0-9_]` | `go_class_unicode_001` | `1ad25a32608bd4c2` | Open |
| 1806 | 1.67× | 106,538 | 63,794 | `zero_run` | `[^A-Z0-9_]` | `go_class_unicode_001` | `1ad25a32608bd4c2` | Open |
| 1807 | 1.67× | 106,538 | 63,794 | `literal_dense` | `[^-a-z0-9.]` | `go_class_unicode_001` | `b239e0e185e5f068` | Open |
| 1808 | 1.67× | 106,538 | 63,794 | `zero_run` | `[^-a-z0-9.]` | `go_class_unicode_001` | `b239e0e185e5f068` | Open |
| 1809 | 1.67× | 106,538 | 63,794 | `literal_dense` | `[^-_.a-z0-9A-Z]` | `go_class_unicode_001` | `9748a2cfdc026a7b` | Open |
| 1810 | 1.67× | 106,538 | 63,794 | `zero_run` | `[^-_.a-z0-9A-Z]` | `go_class_unicode_001` | `9748a2cfdc026a7b` | Open |
| 1811 | 1.67× | 106,538 | 63,794 | `literal_dense` | `[^a-zA-Z0-9-\.]` | `go_class_unicode_001` | `1174856b7c1a5732` | Open |
| 1812 | 1.67× | 106,538 | 63,794 | `zero_run` | `[^a-zA-Z0-9-\.]` | `go_class_unicode_001` | `1174856b7c1a5732` | Open |
| 1813 | 1.67× | 106,538 | 63,794 | `literal_dense` | `[^a-zA-Z0-9._-]` | `go_class_unicode_001` | `15aa2a54adb36edf` | Open |
| 1814 | 1.67× | 106,538 | 63,794 | `zero_run` | `[^a-zA-Z0-9._-]` | `go_class_unicode_001` | `15aa2a54adb36edf` | Open |
| 1815 | 1.67× | 106,538 | 63,794 | `literal_dense` | `[^a-zA-Z0-9-]` | `go_class_unicode_001` | `24f81cb230cda5e4` | Open |
| 1816 | 1.67× | 106,538 | 63,794 | `zero_run` | `[^a-zA-Z0-9-]` | `go_class_unicode_001` | `24f81cb230cda5e4` | Open |
| 1817 | 1.67× | 106,538 | 63,794 | `literal_dense` | `[^A-Za-z0-9._-]` | `go_class_unicode_001` | `75949c69d6af99df` | Open |
| 1818 | 1.67× | 106,538 | 63,794 | `zero_run` | `[^A-Za-z0-9._-]` | `go_class_unicode_001` | `75949c69d6af99df` | Open |
| 1819 | 1.67× | 106,538 | 63,794 | `literal_dense` | `[^A-Za-z0-9_:\-]` | `go_class_unicode_001` | `7880e14dcca4e397` | Open |
| 1820 | 1.67× | 106,538 | 63,794 | `zero_run` | `[^A-Za-z0-9_:\-]` | `go_class_unicode_001` | `7880e14dcca4e397` | Open |
| 1821 | 1.67× | 106,538 | 63,794 | `literal_dense` | `[^-._a-zA-Z0-9]` | `go_class_unicode_001` | `c2b707cd4239e7dd` | Open |
| 1822 | 1.67× | 106,538 | 63,794 | `zero_run` | `[^-._a-zA-Z0-9]` | `go_class_unicode_001` | `c2b707cd4239e7dd` | Open |
| 1823 | 1.67× | 106,538 | 63,794 | `literal_dense` | `[^a-zA-z0-9\-_\.]` | `go_class_unicode_001` | `c7c115701e1f2603` | Open |
| 1824 | 1.67× | 106,538 | 63,794 | `zero_run` | `[^a-zA-z0-9\-_\.]` | `go_class_unicode_001` | `c7c115701e1f2603` | Open |
| 1825 | 1.67× | 106,538 | 63,794 | `literal_dense` | `[^a-zA-Z0-9+=,.@_-]` | `go_class_unicode_001` | `e42c47f79203529f` | Open |
| 1826 | 1.67× | 106,538 | 63,794 | `zero_run` | `[^a-zA-Z0-9+=,.@_-]` | `go_class_unicode_001` | `e42c47f79203529f` | Open |
| 1827 | 1.67× | 106,538 | 63,794 | `literal_dense` | `[^a-zA-Z_\-0-9\.;=]` | `go_class_unicode_001` | `8f7d5279280f89b5` | Open |
| 1828 | 1.67× | 106,538 | 63,794 | `zero_run` | `[^a-zA-Z_\-0-9\.;=]` | `go_class_unicode_001` | `8f7d5279280f89b5` | Open |
| 1829 | 1.67× | 106,538 | 63,794 | `literal_dense` | `[^0-9A-Fa-f]` | `go_class_unicode_002` | `e747efc9c8adfa61` | Open |
| 1830 | 1.67× | 106,538 | 63,794 | `zero_run` | `[^0-9A-Fa-f]` | `go_class_unicode_002` | `e747efc9c8adfa61` | Open |
| 1831 | 1.67× | 106,538 | 63,794 | `literal_dense` | `[^.a-zA-Z0-9_-]` | `go_class_unicode_002` | `e881f0a0c7da14e3` | Open |
| 1832 | 1.67× | 106,538 | 63,794 | `zero_run` | `[^.a-zA-Z0-9_-]` | `go_class_unicode_002` | `e881f0a0c7da14e3` | Open |
| 1833 | 1.67× | 106,590 | 63,832 | `literal_sparse` | `[\u0000-\u0008\u000A-\u001F\u0100-\uFFFF]` | `dotnet_class_unicode_000` | `b094722d3023f481` | Open |
| 1834 | 1.67× | 106,590 | 63,832 | `literal_sparse` | `[^\x09\x0A\x0D\u0020-\uD7FF\uE000-\uFFFD]` | `dotnet_class_unicode_000` | `cfced97f146c237d` | Open |
| 1835 | 1.67× | 106,564 | 63,817 | `literal_sparse` | `[^0-9a-zA-Z\-_.]` | `dotnet_class_unicode_000` | `1f766f37b63b63ab` | Open |
| 1836 | 1.67× | 106,564 | 63,817 | `literal_sparse` | `[^0-9A-Za-z_]` | `dotnet_class_unicode_000` | `b54b0209ab5af932` | Open |
| 1837 | 1.67× | 106,564 | 63,817 | `literal_sparse` | `[^A-Za-z0-9_.]` | `dotnet_class_unicode_000` | `67e5df8323aa12f6` | Open |
| 1838 | 1.67× | 106,564 | 63,817 | `literal_sparse` | `[^A-Za-z0-9_]` | `dotnet_class_unicode_000` | `78cc62c28223fa92` | Open |
| 1839 | 1.67× | 106,564 | 63,817 | `literal_sparse` | `` [^0-9a-zA-Z_`] `` | `go_class_unicode_001` | `34d4f630e94ef194` | Open |
| 1840 | 1.67× | 106,564 | 63,817 | `literal_sparse` | `` [^0-9a-zA-Z_:@#${}`] `` | `go_class_unicode_001` | `a7cb8987f109d00d` | Open |
| 1841 | 1.67× | 106,564 | 63,817 | `literal_sparse` | `[^-a-z0-9.]` | `go_class_unicode_001` | `b239e0e185e5f068` | Open |
| 1842 | 1.67× | 106,564 | 63,817 | `literal_sparse` | `[^-_.a-z0-9A-Z]` | `go_class_unicode_001` | `9748a2cfdc026a7b` | Open |
| 1843 | 1.67× | 106,564 | 63,817 | `literal_sparse` | `[^a-zA-Z0-9-\.]` | `go_class_unicode_001` | `1174856b7c1a5732` | Open |
| 1844 | 1.67× | 106,564 | 63,817 | `literal_sparse` | `[^a-zA-Z0-9._-]` | `go_class_unicode_001` | `15aa2a54adb36edf` | Open |
| 1845 | 1.67× | 106,564 | 63,817 | `literal_sparse` | `[^a-zA-Z0-9-]` | `go_class_unicode_001` | `24f81cb230cda5e4` | Open |
| 1846 | 1.67× | 106,564 | 63,817 | `literal_sparse` | `[^A-Za-z0-9._-]` | `go_class_unicode_001` | `75949c69d6af99df` | Open |
| 1847 | 1.67× | 106,564 | 63,817 | `literal_sparse` | `[^A-Za-z0-9_:\-]` | `go_class_unicode_001` | `7880e14dcca4e397` | Open |
| 1848 | 1.67× | 106,564 | 63,817 | `literal_sparse` | `[^-._a-zA-Z0-9]` | `go_class_unicode_001` | `c2b707cd4239e7dd` | Open |
| 1849 | 1.67× | 106,564 | 63,817 | `literal_sparse` | `[^a-zA-z0-9\-_\.]` | `go_class_unicode_001` | `c7c115701e1f2603` | Open |
| 1850 | 1.67× | 106,564 | 63,817 | `literal_sparse` | `[^a-zA-Z0-9+=,.@_-]` | `go_class_unicode_001` | `e42c47f79203529f` | Open |
| 1851 | 1.67× | 106,564 | 63,817 | `literal_sparse` | `[^a-zA-Z_\-0-9\.;=]` | `go_class_unicode_001` | `8f7d5279280f89b5` | Open |
| 1852 | 1.67× | 106,564 | 63,817 | `literal_sparse` | `[^.a-zA-Z0-9_-]` | `go_class_unicode_002` | `e881f0a0c7da14e3` | Open |
| 1853 | 1.67× | 106,512 | 63,786 | `literal_dense` | `[^a-z ]` | `dotnet_class_unicode_000` | `397ecaaea3eaf38b` | Open |
| 1854 | 1.67× | 106,525 | 63,794 | `space_run` | `[\u0000-\u0008\u000A-\u001F\u0100-\uFFFF]` | `dotnet_class_unicode_000` | `b094722d3023f481` | Open |
| 1855 | 1.67× | 106,525 | 63,794 | `zero_run` | `[\u0000-\u0008\u000A-\u001F\u0100-\uFFFF]` | `dotnet_class_unicode_000` | `b094722d3023f481` | Open |
| 1856 | 1.67× | 106,525 | 63,794 | `newline_run` | `[^\x09\x0A\x0D\u0020-\uD7FF\uE000-\uFFFD]` | `dotnet_class_unicode_000` | `cfced97f146c237d` | Open |
| 1857 | 1.67× | 106,525 | 63,794 | `space_run` | `[^\x09\x0A\x0D\u0020-\uD7FF\uE000-\uFFFD]` | `dotnet_class_unicode_000` | `cfced97f146c237d` | Open |
| 1858 | 1.67× | 106,525 | 63,794 | `zero_run` | `[^\x09\x0A\x0D\u0020-\uD7FF\uE000-\uFFFD]` | `dotnet_class_unicode_000` | `cfced97f146c237d` | Open |
| 1859 | 1.67× | 106,522 | 63,794 | `newline_run` | `.` | `go_class_unicode_001` | `af63a34c86018bb1` | Open |
| 1860 | 1.67× | 106,542 | 63,806 | `space_run` | `(?<id>\S+)(?<version>.*)` | `dotnet_repeat_unicode_000` | `569f8331d783377c` | Open |
| 1861 | 1.67× | 106,541 | 63,806 | `zero_run` | `[^(\w/.)]` | `go_class_unicode_000` | `067d2c2436983bb2` | Open |
| 1862 | 1.67× | 106,541 | 63,806 | `zero_run` | `[^\w@%+=:,./-]` | `go_class_unicode_001` | `a963827a8ee9bcb9` | Open |
| 1863 | 1.67× | 106,499 | 63,786 | `literal_dense` | `[\u0000-\u0008\u000A-\u001F\u0100-\uFFFF]` | `dotnet_class_unicode_000` | `b094722d3023f481` | Open |
| 1864 | 1.67× | 106,499 | 63,786 | `literal_dense` | `[^\x09\x0A\x0D\u0020-\uD7FF\uE000-\uFFFD]` | `dotnet_class_unicode_000` | `cfced97f146c237d` | Open |
| 1865 | 1.67× | 106,606 | 63,856 | `literal_sparse` | `[^(\w/.)]` | `go_class_unicode_000` | `067d2c2436983bb2` | Open |
| 1866 | 1.67× | 106,606 | 63,856 | `literal_sparse` | `[^\w@%+=:,./-]` | `go_class_unicode_001` | `a963827a8ee9bcb9` | Open |
| 1867 | 1.67× | 106,515 | 63,826 | `literal_dense` | `[^(\w/.)]` | `go_class_unicode_000` | `067d2c2436983bb2` | Open |
| 1868 | 1.67× | 106,515 | 63,826 | `literal_dense` | `[^\w@%+=:,./-]` | `go_class_unicode_001` | `a963827a8ee9bcb9` | Open |
| 1869 | 1.67× | 2,547 | 1,528 | `a_run_4096` | `MATRIX_FAN_OUT_CONCURRENCY` | `go_literal_ascii_000` | `4d1a1eec849198b1` | Open |
| 1870 | 1.67× | 2,547 | 1,528 | `a_run_4096` | `Error creating service` | `go_literal_ascii_001` | `f58086b2d6e72f4f` | Open |
| 1871 | 1.67× | 230 | 138 | `empty` | `Duration:\s*(\d+:\d+:\d+\.\d+),\s*start:` | `dotnet_repeat_unicode_005` | `2f5c01989a292f2e` | Open |
| 1872 | 1.66× | 53,290 | 32,050 | `a_run_4096` | `[^0-9a-fA-F]` | `dotnet_class_unicode_000` | `3006bc9df97aaf21` | Open |
| 1873 | 1.66× | 53,290 | 32,050 | `a_run_4096` | `[^0-9a-zA-Z\-_.]` | `dotnet_class_unicode_000` | `1f766f37b63b63ab` | Open |
| 1874 | 1.66× | 53,290 | 32,050 | `a_run_4096` | `[^0-9A-Za-z_]` | `dotnet_class_unicode_000` | `b54b0209ab5af932` | Open |
| 1875 | 1.66× | 53,290 | 32,050 | `a_run_4096` | `[^a-z ]` | `dotnet_class_unicode_000` | `397ecaaea3eaf38b` | Open |
| 1876 | 1.66× | 53,290 | 32,050 | `a_run_4096` | `[^A-Za-z0-9_.]` | `dotnet_class_unicode_000` | `67e5df8323aa12f6` | Open |
| 1877 | 1.66× | 53,290 | 32,050 | `a_run_4096` | `[^A-Za-z0-9_]` | `dotnet_class_unicode_000` | `78cc62c28223fa92` | Open |
| 1878 | 1.66× | 53,290 | 32,050 | `a_run_4096` | `` [^0-9a-zA-Z_`] `` | `go_class_unicode_001` | `34d4f630e94ef194` | Open |
| 1879 | 1.66× | 53,290 | 32,050 | `a_run_4096` | `` [^0-9a-zA-Z_:@#${}`] `` | `go_class_unicode_001` | `a7cb8987f109d00d` | Open |
| 1880 | 1.66× | 53,290 | 32,050 | `a_run_4096` | `[^-a-z0-9.]` | `go_class_unicode_001` | `b239e0e185e5f068` | Open |
| 1881 | 1.66× | 53,290 | 32,050 | `a_run_4096` | `[^-_.a-z0-9A-Z]` | `go_class_unicode_001` | `9748a2cfdc026a7b` | Open |
| 1882 | 1.66× | 53,290 | 32,050 | `a_run_4096` | `[^a-zA-Z0-9-\.]` | `go_class_unicode_001` | `1174856b7c1a5732` | Open |
| 1883 | 1.66× | 53,290 | 32,050 | `a_run_4096` | `[^a-zA-Z0-9._-]` | `go_class_unicode_001` | `15aa2a54adb36edf` | Open |
| 1884 | 1.66× | 53,290 | 32,050 | `a_run_4096` | `[^a-zA-Z0-9-]` | `go_class_unicode_001` | `24f81cb230cda5e4` | Open |
| 1885 | 1.66× | 53,290 | 32,050 | `a_run_4096` | `[^A-Za-z0-9._-]` | `go_class_unicode_001` | `75949c69d6af99df` | Open |
| 1886 | 1.66× | 53,290 | 32,050 | `a_run_4096` | `[^A-Za-z0-9_:\-]` | `go_class_unicode_001` | `7880e14dcca4e397` | Open |
| 1887 | 1.66× | 53,290 | 32,050 | `a_run_4096` | `[^-._a-zA-Z0-9]` | `go_class_unicode_001` | `c2b707cd4239e7dd` | Open |
| 1888 | 1.66× | 53,290 | 32,050 | `a_run_4096` | `[^a-zA-z0-9\-_\.]` | `go_class_unicode_001` | `c7c115701e1f2603` | Open |
| 1889 | 1.66× | 53,290 | 32,050 | `a_run_4096` | `[^a-zA-Z0-9+=,.@_-]` | `go_class_unicode_001` | `e42c47f79203529f` | Open |
| 1890 | 1.66× | 53,290 | 32,050 | `a_run_4096` | `[^a-zA-Z_\-0-9\.;=]` | `go_class_unicode_001` | `8f7d5279280f89b5` | Open |
| 1891 | 1.66× | 53,290 | 32,050 | `a_run_4096` | `[^0-9A-Fa-f]` | `go_class_unicode_002` | `e747efc9c8adfa61` | Open |
| 1892 | 1.66× | 53,290 | 32,050 | `a_run_4096` | `[^.a-zA-Z0-9_-]` | `go_class_unicode_002` | `e881f0a0c7da14e3` | Open |
| 1893 | 1.66× | 833 | 501 | `pattern_text` | `@(namespace\|layout\|page) .+?\n` | `dotnet_alternation_unicode_000` | `a27cee3a091d98ca` | Open |
| 1894 | 1.66× | 3,197 | 1,923 | `a_run_4096` | `[\+\{\\\[\\|\(\)\.\^\$]` | `dotnet_class_ascii_000` | `431dc96f9e1e3e37` | Open |
| 1895 | 1.66× | 53,277 | 32,050 | `a_run_4096` | `[\u0000-\u0008\u000A-\u001F\u0100-\uFFFF]` | `dotnet_class_unicode_000` | `b094722d3023f481` | Open |
| 1896 | 1.66× | 53,277 | 32,050 | `a_run_4096` | `[^\x09\x0A\x0D\u0020-\uD7FF\uE000-\uFFFD]` | `dotnet_class_unicode_000` | `cfced97f146c237d` | Open |
| 1897 | 1.66× | 2,540 | 1,528 | `a_run_4096` | `Invalid Import ID` | `go_literal_ascii_000` | `1cf30b4d94f548ba` | Open |
| 1898 | 1.66× | 53,293 | 32,062 | `a_run_4096` | `[^(\w/.)]` | `go_class_unicode_000` | `067d2c2436983bb2` | Open |
| 1899 | 1.66× | 53,293 | 32,062 | `a_run_4096` | `[^\w@%+=:,./-]` | `go_class_unicode_001` | `a963827a8ee9bcb9` | Open |
| 1900 | 1.66× | 106,456 | 64,089 | `literal_dense` | `\b(?:Legendado\|Leg\|Dublado\|Dub\|[AÁ]udio)\b` | `dotnet_alternation_unicode_anchored_001` | `e5d41db3cafdd14a` | Open |
| 1901 | 1.66× | 4,262 | 2,568 | `pattern_text` | `-?[0-9]+(?:\.[0-9]+)?` | `dotnet_nested_repeat_ascii_000` | `a7731b5c5f001d52` | Open |
| 1902 | 1.66× | 3,638 | 2,197 | `literal_dense` | `(?i)\b(R([0-9]))\b` | `go_class_ascii_anchored_000` | `c97b9e1e82d7a372` | Open |
| 1903 | 1.65× | 228 | 138 | `empty` | `(?i)\b(monday\|tuesday\|wednesday\|thursday\|friday\|saturday\|sunday)\s+at\s+` | `dotnet_alternation_unicode_anchored_001` | `e8448155634a5931` | Open |
| 1904 | 1.65× | 826 | 501 | `pattern_text` | `\[(?:dshow\|in#0) @ \w+\] +"(.+)"` | `dotnet_alternation_unicode_000` | `776d487f54a09943` | Open |
| 1905 | 1.65× | 27,313 | 16,576 | `ascii_prose` | `sq(s\|μm\|mm\|cm\|dm\|m\|km\|mil\|in\|ft\|yd\|mi\|nmi)` | `dotnet_alternation_unicode_000` | `ea226919a81534ae` | Open |
| 1906 | 1.65× | 25,728 | 15,627 | `a_run_65536` | `(?i)\b((HC))\b` | `go_class_ascii_anchored_000` | `3f15eee5607b15d1` | Open |
| 1907 | 1.65× | 25,728 | 15,627 | `a_run_65536` | `(?i)\b(R([0-9]))\b` | `go_class_ascii_anchored_000` | `c97b9e1e82d7a372` | Open |
| 1908 | 1.64× | 4,806 | 2,932 | `literal_sparse` | `/\*!\s*bundlerFriendlyImports\s*\*/` | `dotnet_repeat_unicode_005` | `ccccfa7a524bc409` | Open |
| 1909 | 1.63× | 539 | 330 | `a_run_4096` | `(?i)^\s*["']?(name\|displayName\|version\|author)["']?\s*:\s*(.*?)\s*,?\s*$` | `go_alternation_unicode_anchored_001` | `0af0bf33b7f38008` | Open |
| 1910 | 1.63× | 225 | 138 | `empty` | `(?i)(?:please\s+wait\|try\s+again\s+in\|retry\s+after)\s+(\d+)\s*(?:seconds?\|secs?\|s)\b` | `go_alternation_unicode_anchored_003` | `d99ab5d40de9281e` | Open |
| 1911 | 1.63× | 26,992 | 16,567 | `ascii_prose` | `(?:(?:TV-)\|(?:ТВ-))(\d+)` | `dotnet_alternation_unicode_000` | `42682475e8dcc495` | Open |
| 1912 | 1.63× | 1,616 | 993 | `pattern_text` | `` ['`´] `` | `go_class_unicode_001` | `d2bdfb8c821aadfa` | Open |
| 1913 | 1.63× | 119,531 | 73,468 | `literal_dense` | `(?<role>system\|assistant\|user\|function\|developer):\s+` | `dotnet_alternation_unicode_000` | `ffc0e007a13d2b5b` | Open |
| 1914 | 1.62× | 2,279 | 1,403 | `pattern_text` | `\b(?:19\|20\|21)\d{2}\b` | `dotnet_alternation_unicode_anchored_001` | `79088155b7a24482` | Open |
| 1915 | 1.62× | 224 | 138 | `empty` | `personal.[nusi]` | `go_class_unicode_000` | `14604cedaed1aa26` | Open |
| 1916 | 1.62× | 2,479 | 1,528 | `a_run_4096` | `client_session_end` | `go_literal_ascii_001` | `f0e5f399a977f5e3` | Open |
| 1917 | 1.62× | 11,328 | 6,987 | `alternating` | `(?i)\b((HC))\b` | `go_class_ascii_anchored_000` | `3f15eee5607b15d1` | Open |
| 1918 | 1.62× | 11,328 | 6,987 | `alternating` | `(?i)\b(R([0-9]))\b` | `go_class_ascii_anchored_000` | `c97b9e1e82d7a372` | Open |
| 1919 | 1.62× | 1,936 | 1,195 | `literal_dense` | `(?i)<svg` | `go_class_unicode_000` | `a257a3eed62dd954` | Open |
| 1920 | 1.62× | 1,936 | 1,195 | `literal_sparse` | `(?i)<svg` | `go_class_unicode_000` | `a257a3eed62dd954` | Open |
| 1921 | 1.62× | 1,936 | 1,195 | `newline_run` | `(?i)<svg` | `go_class_unicode_000` | `a257a3eed62dd954` | Open |
| 1922 | 1.62× | 1,936 | 1,195 | `zero_run` | `(?i)<svg` | `go_class_unicode_000` | `a257a3eed62dd954` | Open |
| 1923 | 1.62× | 1,923 | 1,189 | `space_run` | `(?i)<svg` | `go_class_unicode_000` | `a257a3eed62dd954` | Open |
| 1924 | 1.62× | 1,437 | 889 | `unicode_prose` | `^[\/\\\$\%]+$\|^.*[<>].*$` | `dotnet_alternation_unicode_anchored_001` | `e1477baf5c40b5dc` | Open |
| 1925 | 1.61× | 704 | 437 | `pattern_text` | `(/providers/Microsoft\.Management/managementGroups/[^?/]+)\?api-version` | `dotnet_repeat_unicode_000` | `5346d2ad0af4d3df` | Open |
| 1926 | 1.61× | 1,313 | 818 | `a_run_256` | `^[a-fA-F0-9]{64}$\|^restic-check-cache-[0-9]+$` | `go_alternation_ascii_anchored_000` | `4969eadd2b1dcbcf` | Open |
| 1927 | 1.61× | 1,313 | 818 | `a_run_4096` | `^[a-fA-F0-9]{64}$\|^restic-check-cache-[0-9]+$` | `go_alternation_ascii_anchored_000` | `4969eadd2b1dcbcf` | Open |
| 1928 | 1.61× | 1,313 | 818 | `a_run_65536` | `^[a-fA-F0-9]{64}$\|^restic-check-cache-[0-9]+$` | `go_alternation_ascii_anchored_000` | `4969eadd2b1dcbcf` | Open |
| 1929 | 1.61× | 1,313 | 818 | `zero_run` | `^[a-fA-F0-9]{64}$\|^restic-check-cache-[0-9]+$` | `go_alternation_ascii_anchored_000` | `4969eadd2b1dcbcf` | Open |
| 1930 | 1.60× | 2,209 | 1,377 | `a_run_4096` | `(pi\|e)\s*(pi\|e)` | `dotnet_alternation_unicode_000` | `cda9eda0ca351f58` | Open |
| 1931 | 1.60× | 3,079 | 1,923 | `a_run_4096` | `[\u0060\u00B4\u2018\u2019]` | `dotnet_class_unicode_000` | `24a515f55fc63aac` | Open |
| 1932 | 1.60× | 590,029 | 369,449 | `newline_run` | `(?m)^(\s*--.*\|\s*)$` | `go_alternation_unicode_anchored_002` | `612c3770aa230a87` | Open |
| 1933 | 1.60× | 11,623 | 7,279 | `newline_run` | `\b(espa[ñn]ol\|spanish\|castellano\|spa)\b` | `dotnet_alternation_unicode_anchored_001` | `e40bff71591b2dc0` | Open |
| 1934 | 1.60× | 11,623 | 7,279 | `space_run` | `\b(espa[ñn]ol\|spanish\|castellano\|spa)\b` | `dotnet_alternation_unicode_anchored_001` | `e40bff71591b2dc0` | Open |
| 1935 | 1.60× | 11,623 | 7,279 | `zero_run` | `\b(espa[ñn]ol\|spanish\|castellano\|spa)\b` | `dotnet_alternation_unicode_anchored_001` | `e40bff71591b2dc0` | Open |
| 1936 | 1.59× | 1,407 | 883 | `ascii_prose` | `^[\/\\\$\%]+$\|^.*[<>].*$` | `dotnet_alternation_unicode_anchored_001` | `e1477baf5c40b5dc` | Open |
| 1937 | 1.59× | 862,316 | 541,334 | `a_run_65536` | `\<[^\[\]]*\>$` | `dotnet_repeat_unicode_anchored_003` | `d5efe34187ba4d05` | Open |
| 1938 | 1.59× | 240,666 | 151,102 | `unicode_prose` | `\p{IsArabic}\|\p{IsArmenian}\|\p{IsHebrew}\|\p{IsSyriac}\|\p{IsThaana}` | `dotnet_class_unicode_000` | `77981fd17bdd0a57` | Open |
| 1939 | 1.59× | 522 | 328 | `a_run_4096` | `^\s*async\s+\([^)]*\)\s*=>` | `dotnet_repeat_unicode_anchored_001` | `4f4d8f9d7f0053ae` | Open |
| 1940 | 1.59× | 2,694 | 1,696 | `pattern_text` | `([a-fA-F0-9]{9,}\|([^\/])+\.([^\/]){2,}\|((n\|k\|u\|L\|t\|S)[a-zA-Z0-9]{5,}(CNTRL\|Djz1H\|LV5CY\|mxgaY\|jNy1b))\|(([^\/])+\@passkey))` | `go_alternation_unicode_000` | `36f82b26127026e4` | Open |
| 1941 | 1.59× | 1,521 | 958 | `pattern_text` | `(Dual\|[Nn]acional\|[Dd]ublado)` | `dotnet_alternation_ascii_000` | `0f886f2f54607566` | Open |
| 1942 | 1.59× | 108,158 | 68,210 | `literal_dense` | `\<[^\[\]]*\>$` | `dotnet_repeat_unicode_anchored_003` | `d5efe34187ba4d05` | Open |
| 1943 | 1.58× | 3,629 | 2,290 | `a_run_256` | `[\s@=/]` | `dotnet_class_unicode_000` | `aa17603fe49c597c` | Open |
| 1944 | 1.58× | 3,629 | 2,290 | `a_run_256` | `[\s\\/:?*]` | `go_class_unicode_001` | `4e94beb83a4c6386` | Open |
| 1945 | 1.58× | 3,629 | 2,290 | `a_run_256` | `[\s~+]` | `go_class_unicode_002` | `fa4b5f4ede94746b` | Open |
| 1946 | 1.58× | 2,087 | 1,318 | `a_run_256` | `^[^\r\n\f<>*%&:?+/\\]{0,128}$` | `dotnet_repeat_unicode_anchored_002` | `99d841d641cc037c` | Open |
| 1947 | 1.58× | 2,136 | 1,349 | `pattern_text` | `\b(?:Partita\s*IVA\|P\.?\s?IVA\|C\.?F\.?)\s*[:#]?\s*\d{11}\b` | `go_alternation_unicode_anchored_003` | `dd6671dfffcac58d` | Open |
| 1948 | 1.58× | 107,974 | 68,258 | `literal_sparse` | `\<[^\[\]]*\>$` | `dotnet_repeat_unicode_anchored_003` | `d5efe34187ba4d05` | Open |
| 1949 | 1.58× | 3,621 | 2,290 | `a_run_256` | `[^A-Za-z0-9_.,:/\@-￿FFFF\n-]` | `go_class_unicode_001` | `d6dbef55502a8646` | Open |
| 1950 | 1.58× | 107,884 | 68,246 | `zero_run` | `\<[^\[\]]*\>$` | `dotnet_repeat_unicode_anchored_003` | `d5efe34187ba4d05` | Open |
| 1951 | 1.58× | 7,872 | 4,980 | `a_run_4096` | `(?i)\b(?:is\|type):(?:pr\|pull-?request)\b` | `go_alternation_unicode_anchored_003` | `5ebf1ac775da4d7c` | Open |
| 1952 | 1.58× | 32,929 | 20,839 | `a_run_65536` | `class="([^"]*)"\|class='([^']*)'` | `go_alternation_unicode_002` | `66fce3ca076a7b90` | Open |
| 1953 | 1.58× | 218 | 138 | `empty` | `device="(?<device>[^"]+)"` | `dotnet_repeat_unicode_003` | `294e4c441c326211` | Open |
| 1954 | 1.58× | 218 | 138 | `empty` | `tmpdir="(?<tmpdir>[^"]+)"` | `dotnet_repeat_unicode_003` | `9e9a1b3d42c74361` | Open |
| 1955 | 1.58× | 4,662 | 2,952 | `a_run_256` | `` (?m)(?:[ \t("`]\|^) `` | `go_alternation_ascii_anchored_001` | `c7e6d604d2e06687` | Open |
| 1956 | 1.58× | 3,616 | 2,290 | `a_run_256` | `[[:^ascii:]/\\<>:"\|?*]` | `go_class_unicode_001` | `2def76cda7b53012` | Open |
| 1957 | 1.58× | 1,304 | 826 | `ascii_prose` | `^([^/]+/[^/]+\|(The Go Pro\|Font Awesome ).+\|Build \{\{.+\}\}\|Copyright .+ the Syncthing Authors\.)$` | `go_alternation_unicode_anchored_000` | `9c133946eaa52820` | Open |
| 1958 | 1.58× | 3,630 | 2,302 | `a_run_256` | `[^-\w.]` | `go_class_unicode_001` | `3afc99f6ee35af37` | Open |
| 1959 | 1.58× | 3,630 | 2,302 | `a_run_256` | `[^\w.-_]` | `go_class_unicode_001` | `3b62754907622e84` | Open |
| 1960 | 1.58× | 545,550 | 345,997 | `ascii_prose` | `^(?i)false\|true\|on$` | `go_alternation_unicode_anchored_004` | `995a37ce1d9f7bc4` | Open |
| 1961 | 1.58× | 3,629 | 2,302 | `a_run_256` | `\s\|_\|\W` | `dotnet_alternation_unicode_001` | `2d43f418fb936bfa` | Open |
| 1962 | 1.58× | 3,629 | 2,302 | `a_run_256` | `[^a-zA-Z0-9-:._=\p{L}]` | `go_class_unicode_001` | `63a482af13914250` | Open |
| 1963 | 1.58× | 3,629 | 2,302 | `a_run_256` | `[^a-zA-Z0-9-_./\p{L}]` | `go_class_unicode_001` | `826d40e42b993688` | Open |
| 1964 | 1.58× | 3,629 | 2,302 | `a_run_256` | `[^_\pN\pL]` | `go_class_unicode_001` | `4959136dea049e9a` | Open |
| 1965 | 1.58× | 3,629 | 2,302 | `a_run_256` | `[^\w-]` | `go_class_unicode_001` | `8d8e75dc547d28ff` | Open |
| 1966 | 1.58× | 3,629 | 2,302 | `a_run_256` | `[^\w.]` | `go_class_unicode_001` | `8d98b5dc5485ea44` | Open |
| 1967 | 1.58× | 3,628 | 2,302 | `a_run_256` | `(\([\p{IsCyrillic}\W]+\))\|(^[\p{IsCyrillic}\W\d]+\/ )\|([\p{IsCyrillic} \-]+,+)\|([\p{IsCyrillic}]+)` | `dotnet_alternation_unicode_anchored_001` | `1a2f5cbdcc293443` | Open |
| 1968 | 1.58× | 3,628 | 2,302 | `a_run_256` | `[^\p{L}\p{N}\s]` | `dotnet_class_unicode_000` | `69c9a674fe03ba1e` | Open |
| 1969 | 1.58× | 3,628 | 2,302 | `a_run_256` | `[^\w_]` | `dotnet_class_unicode_000` | `8d5f79dc5455bf09` | Open |
| 1970 | 1.58× | 3,628 | 2,302 | `a_run_256` | `[^\pL\pN_.-]` | `go_class_unicode_001` | `3c7b8c6bb67a9bcd` | Open |
| 1971 | 1.57× | 3,624 | 2,302 | `a_run_256` | `[^a-zA-Z\d_.-]` | `go_class_unicode_001` | `97aa36878340c22f` | Open |
| 1972 | 1.57× | 3,624 | 2,302 | `a_run_256` | `[^ -:<-~\p{L}]` | `go_class_unicode_002` | `f4d0bc8405dd559b` | Open |
| 1973 | 1.57× | 1,376 | 877 | `pattern_text` | `(.*?)/resourcegroups/(?<rgname>\S+)/providers/(.*?)` | `dotnet_repeat_unicode_001` | `e36ca34755376885` | Open |
| 1974 | 1.57× | 106,669 | 67,996 | `literal_sparse` | `(([0-9]+)x([0-9]+)[^0-9]*)$` | `dotnet_repeat_unicode_anchored_000` | `7cd86f21a5b269dc` | Open |
| 1975 | 1.57× | 1,331 | 849 | `pattern_text` | `(([=><%!])+\|)( \|)((\d\|_)+)` | `go_alternation_unicode_000` | `123192f4293be808` | Open |
| 1976 | 1.57× | 53,996 | 34,454 | `a_run_4096` | `\<[^\[\]]*\>$` | `dotnet_repeat_unicode_anchored_003` | `d5efe34187ba4d05` | Open |
| 1977 | 1.57× | 348,338 | 222,526 | `alternating` | `\b\d{4}[-\s]?\d{4}[-\s]?\d{4}[-\s]?\d{4}\b` | `dotnet_repeat_unicode_anchored_003` | `f2c0371ddd5cbc30` | Open |
| 1978 | 1.57× | 4,074 | 2,603 | `newline_run` | `quarantine_non_executables_on_write requires quarantine_and_security_center_registration` | `go_literal_ascii_001` | `d7253664f3f3fbf6` | Open |
| 1979 | 1.57× | 4,074 | 2,603 | `zero_run` | `quarantine_non_executables_on_write requires quarantine_and_security_center_registration` | `go_literal_ascii_001` | `d7253664f3f3fbf6` | Open |
| 1980 | 1.56× | 232,366 | 149,118 | `ascii_prose` | `\b\d{4}[-\s]?\d{4}[-\s]?\d{4}[-\s]?\d{4}\b` | `dotnet_repeat_unicode_anchored_003` | `f2c0371ddd5cbc30` | Open |
| 1981 | 1.56× | 4,050 | 2,603 | `literal_sparse` | `quarantine_non_executables_on_write requires quarantine_and_security_center_registration` | `go_literal_ascii_001` | `d7253664f3f3fbf6` | Open |
| 1982 | 1.56× | 529 | 340 | `a_run_4096` | `\bE(\d{2,4}[A-Za-z]?)$` | `dotnet_repeat_unicode_anchored_004` | `b6817650a25f53ba` | Open |
| 1983 | 1.56× | 529 | 340 | `a_run_4096` | `\bS(\d{2,4})E(\d{2,4}[A-Za-z]?)$` | `dotnet_repeat_unicode_anchored_004` | `488bda679e60531e` | Open |
| 1984 | 1.56× | 14,497 | 9,319 | `alternating` | `class="([^"]*)"\|class='([^']*)'` | `go_alternation_unicode_002` | `66fce3ca076a7b90` | Open |
| 1985 | 1.55× | 34,146 | 21,972 | `ascii_prose` | `(?i)\bSIRET\s*[:#]?\s*\d{3}\s?\d{3}\s?\d{3}\s?(?:\d{5}\|\d{3}\s?\d{2})\b` | `go_alternation_unicode_anchored_002` | `3873ff3557462216` | Open |
| 1986 | 1.55× | 4,045 | 2,603 | `space_run` | `quarantine_non_executables_on_write requires quarantine_and_security_center_registration` | `go_literal_ascii_001` | `d7253664f3f3fbf6` | Open |
| 1987 | 1.55× | 1,403 | 903 | `pattern_text` | `(.*?)AccountName=(?<resourceType>\S+);AccountKey=(.*?)` | `dotnet_repeat_unicode_000` | `8cf7fb378f21d104` | Open |
| 1988 | 1.55× | 2,064 | 1,331 | `pattern_text` | `(?im)(?:^\|[,(])\s*("?[a-z_][a-z0-9_]*"?)\s+varchar\s*\(\s*(\d+)\s*\)` | `go_alternation_unicode_anchored_003` | `405c697e233a4eac` | Open |
| 1989 | 1.55× | 4,036 | 2,603 | `literal_sparse` | `was not provisioned using batch mode, and cannot be read by this data source` | `go_literal_ascii_001` | `ebde7262843f23e1` | Open |
| 1990 | 1.55× | 4,036 | 2,603 | `newline_run` | `was not provisioned using batch mode, and cannot be read by this data source` | `go_literal_ascii_001` | `ebde7262843f23e1` | Open |
| 1991 | 1.55× | 4,036 | 2,603 | `zero_run` | `was not provisioned using batch mode, and cannot be read by this data source` | `go_literal_ascii_001` | `ebde7262843f23e1` | Open |
| 1992 | 1.55× | 1,584 | 1,023 | `pattern_text` | `(?i)(^\|[^[:alnum:]_-])(drive\|submit)([^[:alnum:]_-]\|$)` | `go_alternation_unicode_anchored_000` | `14e2b0baa76cd9a3` | Open |
| 1993 | 1.55× | 786,474 | 508,222 | `a_run_65536` | `\s*?([\d\.]+)\s*?([^\d\s\.]+)\s*?` | `dotnet_repeat_unicode_001` | `2f3bac3443f3262a` | Open |
| 1994 | 1.55× | 701 | 453 | `pattern_text` | `["'](/ui/[A-Za-z0-9_.-]+(?:/[A-Za-z0-9_.-]+)*)["']` | `go_nested_repeat_ascii_000` | `17dcb9b797e82f97` | Open |
| 1995 | 1.54× | 2,945 | 1,910 | `pattern_text` | `(?i)(pass(word\|phrase\|code)?\|pin)` | `go_alternation_unicode_000` | `c1ec70e12bcb845b` | Open |
| 1996 | 1.54× | 98,344 | 63,794 | `zero_run` | `[^0-9/+-]` | `go_class_unicode_001` | `ba0b966794f4f97e` | Open |
| 1997 | 1.54× | 98,333 | 63,794 | `zero_run` | `[^[:digit:].]` | `go_class_unicode_001` | `d1c111a61d301c7e` | Open |
| 1998 | 1.54× | 98,346 | 63,806 | `newline_run` | `\s*?([\d\.]+)\s*?([^\d\s\.]+)\s*?` | `dotnet_repeat_unicode_001` | `2f3bac3443f3262a` | Open |
| 1999 | 1.54× | 98,346 | 63,806 | `space_run` | `\s*?([\d\.]+)\s*?([^\d\s\.]+)\s*?` | `dotnet_repeat_unicode_001` | `2f3bac3443f3262a` | Open |
| 2000 | 1.54× | 98,406 | 63,856 | `literal_sparse` | `\s*?([\d\.]+)\s*?([^\d\s\.]+)\s*?` | `dotnet_repeat_unicode_001` | `2f3bac3443f3262a` | Open |
| 2001 | 1.54× | 98,322 | 63,826 | `literal_dense` | `\s*?([\d\.]+)\s*?([^\d\s\.]+)\s*?` | `dotnet_repeat_unicode_001` | `2f3bac3443f3262a` | Open |
| 2002 | 1.54× | 4,007 | 2,603 | `space_run` | `was not provisioned using batch mode, and cannot be read by this data source` | `go_literal_ascii_001` | `ebde7262843f23e1` | Open |
| 2003 | 1.54× | 212 | 138 | `empty` | `(?i)\b(?:is\|type):(?:pr\|pull-?request)\b` | `go_alternation_unicode_anchored_003` | `5ebf1ac775da4d7c` | Open |
| 2004 | 1.54× | 510 | 332 | `a_run_4096` | `\[(\d{4})\]$` | `dotnet_repeat_unicode_anchored_004` | `ffa60dc928fe0812` | Open |
| 2005 | 1.54× | 510 | 332 | `a_run_4096` | `\(\d{4}\)$` | `dotnet_repeat_unicode_anchored_005` | `573b5cba01912312` | Open |
| 2006 | 1.54× | 9,889 | 6,439 | `unicode_prose` | `class="([^"]*)"\|class='([^']*)'` | `go_alternation_unicode_002` | `66fce3ca076a7b90` | Open |
| 2007 | 1.53× | 9,761 | 6,359 | `ascii_prose` | `class="([^"]*)"\|class='([^']*)'` | `go_alternation_unicode_002` | `66fce3ca076a7b90` | Open |
| 2008 | 1.53× | 49,194 | 32,062 | `a_run_4096` | `\s*?([\d\.]+)\s*?([^\d\s\.]+)\s*?` | `dotnet_repeat_unicode_001` | `2f3bac3443f3262a` | Open |
| 2009 | 1.53× | 1,058 | 690 | `pattern_text` | `-----BEGIN [A-Z0-9 ]*(?:PRIVATE KEY\|CERTIFICATE)-----` | `go_alternation_ascii_000` | `791be50834a9f807` | Open |
| 2010 | 1.53× | 995 | 650 | `pattern_text` | `(srcset)\s*=\s*"(content/[^"]+)"` | `dotnet_repeat_unicode_001` | `dbcb4d778bf40bd1` | Open |
| 2011 | 1.53× | 672 | 439 | `a_run_256` | `\&xl=(?<size>\d+)` | `dotnet_repeat_unicode_002` | `0f73a5fbee7e3fb2` | Open |
| 2012 | 1.53× | 3,363 | 2,197 | `literal_sparse` | `(?i)\b(R([0-9]))\b` | `go_class_ascii_anchored_000` | `c97b9e1e82d7a372` | Open |
| 2013 | 1.53× | 505 | 330 | `a_run_4096` | `^\<a +(?:name\|id)=\"([\w \-\.]+)\" *\>$` | `dotnet_alternation_unicode_anchored_000` | `0f877d9b66791c74` | Open |
| 2014 | 1.53× | 211 | 138 | `empty` | `\b(go (test\|build\|vet\|run\|mod\|get\|install\|generate\|work\|clean)\|brew (install\|upgrade\|uninstall\|reinstall\|tap)\|golangci-lint\|gofmt\|pytest\|python3? -m\|uv (run\|pip` … | `go_alternation_ascii_anchored_001` | `9d2b9d5fe029d5e2` | Open |
| 2015 | 1.53× | 1,195 | 782 | `pattern_text` | `mountpoint="(?<mountpoint>[^"]+)"` | `dotnet_repeat_unicode_003` | `bbd6a1a34414de53` | Open |
| 2016 | 1.53× | 670 | 439 | `a_run_256` | `<script\s+type="importmap"\s*>\s*</script>` | `dotnet_repeat_unicode_005` | `4dbfb6718a60010e` | Open |
| 2017 | 1.53× | 12,014 | 7,872 | `literal_sparse` | `\b(espa[ñn]ol\|spanish\|castellano\|spa)\b` | `dotnet_alternation_unicode_anchored_001` | `e40bff71591b2dc0` | Open |
| 2018 | 1.52× | 7,591 | 4,980 | `a_run_4096` | `(?i)mutually exclusive\|conflicting` | `go_alternation_unicode_002` | `107bcd072cc92f93` | Open |
| 2019 | 1.52× | 3,328 | 2,187 | `space_run` | `(?i)\b((HC))\b` | `go_class_ascii_anchored_000` | `3f15eee5607b15d1` | Open |
| 2020 | 1.52× | 3,328 | 2,187 | `space_run` | `(?i)\b(R([0-9]))\b` | `go_class_ascii_anchored_000` | `c97b9e1e82d7a372` | Open |
| 2021 | 1.52× | 3,338 | 2,197 | `newline_run` | `(?i)\b((HC))\b` | `go_class_ascii_anchored_000` | `3f15eee5607b15d1` | Open |
| 2022 | 1.52× | 3,338 | 2,197 | `zero_run` | `(?i)\b((HC))\b` | `go_class_ascii_anchored_000` | `3f15eee5607b15d1` | Open |
| 2023 | 1.52× | 3,338 | 2,197 | `newline_run` | `(?i)\b(R([0-9]))\b` | `go_class_ascii_anchored_000` | `c97b9e1e82d7a372` | Open |
| 2024 | 1.52× | 3,338 | 2,197 | `zero_run` | `(?i)\b(R([0-9]))\b` | `go_class_ascii_anchored_000` | `c97b9e1e82d7a372` | Open |
| 2025 | 1.52× | 989 | 651 | `pattern_text` | ` HTTP/([0-9])  ` | `go_class_ascii_000` | `87e373cb3488672f` | Open |
| 2026 | 1.52× | 5,108 | 3,365 | `pattern_text` | `HIDRATORRENTS\.ORG\|\[?Erai-raws\]?\|\[?Anime Time\]?\|COMANDO4K\.COM\|COMANDO\.TO\|VEMTORRENT\.COM\|VACATORRENT\.COM` | `dotnet_alternation_ascii_000` | `275c16a2c32de408` | Open |
| 2027 | 1.52× | 4,818 | 3,178 | `literal_sparse` | `Commands.Common` | `dotnet_class_unicode_000` | `082bd6885398effe` | Open |
| 2028 | 1.52× | 959 | 633 | `pattern_text` | `personal.[nusi]` | `go_class_unicode_000` | `14604cedaed1aa26` | Open |
| 2029 | 1.51× | 1,271 | 839 | `pattern_text` | `([0-9A-F]+)(?:\.\.([0-9A-F]+))?\s*;\s*InCB\s*;\s*(\w+)\s*#.*` | `dotnet_nested_repeat_unicode_000` | `8409775de695532f` | Open |
| 2030 | 1.51× | 4,414 | 2,919 | `literal_dense` | `class="([^"]*)"\|class='([^']*)'` | `go_alternation_unicode_002` | `66fce3ca076a7b90` | Open |
| 2031 | 1.51× | 2,304 | 1,528 | `a_run_4096` | `0\.200 0\.200 0\.200 rg` | `go_literal_ascii_000` | `87e2e78e0bc241e0` | Open |
| 2032 | 1.51× | 208 | 138 | `empty` | `password[:][ ]*["]([^"]*)["]` | `dotnet_repeat_unicode_005` | `0c8ac6a1f2762e67` | Open |
| 2033 | 1.51× | 208 | 138 | `empty` | `username[:][ ]*["]([^"]*)["]` | `dotnet_repeat_unicode_005` | `49360784bc3aca96` | Open |
| 2034 | 1.51× | 208 | 138 | `empty` | `authtype[:][ ]*["]([^"]*)["]` | `dotnet_repeat_unicode_006` | `6f4f6dc302918304` | Open |
| 2035 | 1.51× | 846 | 562 | `pattern_text` | `([\?&])api-version=[^&]+` | `dotnet_repeat_unicode_000` | `54538ca68f1e8440` | Open |
| 2036 | 1.50× | 5,414 | 3,598 | `literal_sparse` | `[&\|<>()^%!"]` | `go_class_ascii_000` | `288ff79f097b11ea` | Open |
| 2037 | 1.50× | 3,445 | 2,290 | `a_run_256` | `[^a-zA-Zа-яА-ЯёЁ0-9]+` | `dotnet_repeat_unicode_006` | `a3948a401eb040d4` | Open |
| 2038 | 1.50× | 3,445 | 2,290 | `a_run_256` | `[\.\s\(\)\[\]]+` | `dotnet_repeat_unicode_006` | `37e379b2f778e280` | Open |
| 2039 | 1.50× | 3,445 | 2,290 | `a_run_256` | `[-\.\(\)\s]+` | `dotnet_repeat_unicode_006` | `ae963615d6ca5ea5` | Open |
| 2040 | 1.50× | 3,445 | 2,290 | `a_run_256` | `[^\u0000-\u007F]+` | `dotnet_repeat_unicode_006` | `aa497172bbbfeea0` | Open |
| 2041 | 1.50× | 3,445 | 2,290 | `a_run_256` | `[^\u0001-\u00FF]+` | `dotnet_repeat_unicode_006` | `c51c321d2f3e9bd0` | Open |
| 2042 | 1.50× | 4,798 | 3,190 | `literal_sparse` | `Season\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_001` | `c017bec919529a96` | Open |
| 2043 | 1.50× | 1,385 | 922 | `pattern_text` | `` ^[^`].*?[`]+.*?[^`]$\|^[`].*[`]+.*[`]$\|^[`]+.*[^`]$\|^[^`].*[`]+$ `` | `go_alternation_unicode_anchored_002` | `982abe3ced31a469` | Open |
| 2044 | 1.50× | 207 | 138 | `empty` | `\b(?:19\|20\|21)\d{2}\b` | `dotnet_alternation_unicode_anchored_001` | `79088155b7a24482` | Open |
| 2045 | 1.50× | 1,065 | 711 | `pattern_text` | `portable[\d\.]*-` | `dotnet_repeat_unicode_005` | `abd8093536927775` | Open |
| 2046 | 1.50× | 223,295 | 149,118 | `ascii_prose` | `(?:^\|[^A-Za-z0-9+/])(?:[A-Za-z0-9+/]{40,}={0,2})(?:$\|[^A-Za-z0-9+/=])` | `go_alternation_unicode_anchored_003` | `bb1537ecc0e0ba3b` | Open |
| 2047 | 1.50× | 3,445 | 2,302 | `a_run_256` | `\p{Pd}+` | `dotnet_repeat_unicode_006` | `46b0384d5ad4c31a` | Open |
| 2048 | 1.50× | 5,384 | 3,598 | `literal_sparse` | `[/\\<>:"\|?*]` | `go_class_ascii_000` | `259b11fbabe26365` | Open |
| 2049 | 1.50× | 5,384 | 3,598 | `literal_sparse` | `[\\/:"<>\|?*]` | `go_class_ascii_000` | `31010c4420bc2685` | Open |
| 2050 | 1.49× | 496 | 332 | `pattern_text` | `\bS(\d{2,4})E(\d{2,4}[A-Za-z]?)$` | `dotnet_repeat_unicode_anchored_004` | `488bda679e60531e` | Open |
| 2051 | 1.49× | 14,272 | 9,588 | `newline_run` | `(?i)\b(?:is\|type):(?:pr\|pull-?request)\b` | `go_alternation_unicode_anchored_003` | `5ebf1ac775da4d7c` | Open |
| 2052 | 1.49× | 14,272 | 9,588 | `space_run` | `(?i)\b(?:is\|type):(?:pr\|pull-?request)\b` | `go_alternation_unicode_anchored_003` | `5ebf1ac775da4d7c` | Open |
| 2053 | 1.49× | 14,272 | 9,588 | `zero_run` | `(?i)\b(?:is\|type):(?:pr\|pull-?request)\b` | `go_alternation_unicode_anchored_003` | `5ebf1ac775da4d7c` | Open |
| 2054 | 1.49× | 39,995 | 26,883 | `a_run_65536` | `[/\\<>:"\|?*]` | `go_class_ascii_000` | `259b11fbabe26365` | Open |
| 2055 | 1.49× | 39,995 | 26,883 | `a_run_65536` | `[&\|<>()^%!"]` | `go_class_ascii_000` | `288ff79f097b11ea` | Open |
| 2056 | 1.49× | 39,995 | 26,883 | `a_run_65536` | `[\\/:"<>\|?*]` | `go_class_ascii_000` | `31010c4420bc2685` | Open |
| 2057 | 1.49× | 3,867 | 2,603 | `literal_dense` | `quarantine_non_executables_on_write requires quarantine_and_security_center_registration` | `go_literal_ascii_001` | `d7253664f3f3fbf6` | Open |
| 2058 | 1.49× | 205 | 138 | `empty` | `\b(?:CUI\|CIF)\s*[:#]?\s*(?:RO)?\d{2,10}\b` | `go_alternation_unicode_anchored_003` | `d8f19cbbd7f51497` | Open |
| 2059 | 1.49× | 33,075 | 22,269 | `unicode_prose` | `(length\|capacity) [0-9]+` | `go_alternation_ascii_000` | `95ac1f1d296f66f9` | Open |
| 2060 | 1.49× | 1,047 | 705 | `pattern_text` | `(\w+): (\S+\|\z)` | `go_alternation_unicode_anchored_000` | `902e30f0743e2fe7` | Open |
| 2061 | 1.48× | 328,477 | 221,247 | `unicode_prose` | `\p{Pd}` | `dotnet_class_unicode_000` | `1b5f3ab0bac3df55` | Open |
| 2062 | 1.48× | 3,856 | 2,603 | `newline_run` | `quarantine_non_executables_on_write requires detect_non_executables_on_write` | `go_literal_ascii_000` | `670a9504c70a70a0` | Open |
| 2063 | 1.48× | 3,856 | 2,603 | `zero_run` | `quarantine_non_executables_on_write requires detect_non_executables_on_write` | `go_literal_ascii_000` | `670a9504c70a70a0` | Open |
| 2064 | 1.48× | 14,188 | 9,588 | `literal_dense` | `(?i)\b(?:is\|type):(?:pr\|pull-?request)\b` | `go_alternation_unicode_anchored_003` | `5ebf1ac775da4d7c` | Open |
| 2065 | 1.48× | 204 | 138 | `empty` | `(?i)(sk-[a-zA-Z0-9]{8,}\|sk_live_[a-zA-Z0-9]+\|Bearer\s+[a-zA-Z0-9._\-]+\|(?:key\|token)=[a-zA-Z0-9._\-]+)` | `go_alternation_unicode_000` | `bae33f2877b4e2f1` | Open |
| 2066 | 1.48× | 4,312 | 2,920 | `literal_sparse` | `class="([^"]*)"\|class='([^']*)'` | `go_alternation_unicode_002` | `66fce3ca076a7b90` | Open |
| 2067 | 1.48× | 1,949 | 1,321 | `pattern_text` | `(?i)(^\|[^A-Za-z])liza($\|[^A-Za-z0-9])\|liza-mas/liza` | `go_alternation_unicode_anchored_004` | `4687097e646292b1` | Open |
| 2068 | 1.48× | 1,043 | 707 | `pattern_text` | `device="(?<device>[^"]+)"` | `dotnet_repeat_unicode_003` | `294e4c441c326211` | Open |
| 2069 | 1.48× | 1,043 | 707 | `pattern_text` | `tmpdir="(?<tmpdir>[^"]+)"` | `dotnet_repeat_unicode_003` | `9e9a1b3d42c74361` | Open |
| 2070 | 1.48× | 1,127 | 764 | `pattern_text` | `\[(.*)(HDTV\|Bluray\|4k\|DVDRIP)(.*)\]` | `dotnet_alternation_unicode_000` | `d79c3efc040ed8df` | Open |
| 2071 | 1.47× | 54,793 | 37,174 | `ascii_prose` | `d+(.d+)+` | `dotnet_nested_repeat_unicode_000` | `20c182a31b919d3f` | Open |
| 2072 | 1.47× | 17,531 | 11,907 | `alternating` | `[/\\<>:"\|?*]` | `go_class_ascii_000` | `259b11fbabe26365` | Open |
| 2073 | 1.47× | 17,531 | 11,907 | `alternating` | `[&\|<>()^%!"]` | `go_class_ascii_000` | `288ff79f097b11ea` | Open |
| 2074 | 1.47× | 17,531 | 11,907 | `alternating` | `[\\/:"<>\|?*]` | `go_class_ascii_000` | `31010c4420bc2685` | Open |
| 2075 | 1.47× | 3,832 | 2,603 | `literal_sparse` | `quarantine_non_executables_on_write requires detect_non_executables_on_write` | `go_literal_ascii_000` | `670a9504c70a70a0` | Open |
| 2076 | 1.47× | 3,370 | 2,290 | `a_run_256` | `[^0-9a-fA-F]` | `dotnet_class_unicode_000` | `3006bc9df97aaf21` | Open |
| 2077 | 1.47× | 3,370 | 2,290 | `a_run_256` | `[^0-9a-zA-Z\-_.]` | `dotnet_class_unicode_000` | `1f766f37b63b63ab` | Open |
| 2078 | 1.47× | 3,370 | 2,290 | `a_run_256` | `[^0-9A-Za-z_]` | `dotnet_class_unicode_000` | `b54b0209ab5af932` | Open |
| 2079 | 1.47× | 3,370 | 2,290 | `a_run_256` | `[^a-z ]` | `dotnet_class_unicode_000` | `397ecaaea3eaf38b` | Open |
| 2080 | 1.47× | 3,370 | 2,290 | `a_run_256` | `[^A-Za-z0-9_.]` | `dotnet_class_unicode_000` | `67e5df8323aa12f6` | Open |
| 2081 | 1.47× | 3,370 | 2,290 | `a_run_256` | `[^A-Za-z0-9_]` | `dotnet_class_unicode_000` | `78cc62c28223fa92` | Open |
| 2082 | 1.47× | 3,370 | 2,290 | `a_run_256` | `` [^0-9a-zA-Z_`] `` | `go_class_unicode_001` | `34d4f630e94ef194` | Open |
| 2083 | 1.47× | 3,370 | 2,290 | `a_run_256` | `` [^0-9a-zA-Z_:@#${}`] `` | `go_class_unicode_001` | `a7cb8987f109d00d` | Open |
| 2084 | 1.47× | 3,370 | 2,290 | `a_run_256` | `[^-a-z0-9.]` | `go_class_unicode_001` | `b239e0e185e5f068` | Open |
| 2085 | 1.47× | 3,370 | 2,290 | `a_run_256` | `[^-_.a-z0-9A-Z]` | `go_class_unicode_001` | `9748a2cfdc026a7b` | Open |
| 2086 | 1.47× | 3,370 | 2,290 | `a_run_256` | `[^a-zA-Z0-9-\.]` | `go_class_unicode_001` | `1174856b7c1a5732` | Open |
| 2087 | 1.47× | 3,370 | 2,290 | `a_run_256` | `[^a-zA-Z0-9._-]` | `go_class_unicode_001` | `15aa2a54adb36edf` | Open |
| 2088 | 1.47× | 3,370 | 2,290 | `a_run_256` | `[^a-zA-Z0-9-]` | `go_class_unicode_001` | `24f81cb230cda5e4` | Open |
| 2089 | 1.47× | 3,370 | 2,290 | `a_run_256` | `[^A-Za-z0-9._-]` | `go_class_unicode_001` | `75949c69d6af99df` | Open |
| 2090 | 1.47× | 3,370 | 2,290 | `a_run_256` | `[^A-Za-z0-9_:\-]` | `go_class_unicode_001` | `7880e14dcca4e397` | Open |
| 2091 | 1.47× | 3,370 | 2,290 | `a_run_256` | `[^-._a-zA-Z0-9]` | `go_class_unicode_001` | `c2b707cd4239e7dd` | Open |
| 2092 | 1.47× | 3,370 | 2,290 | `a_run_256` | `[^a-zA-z0-9\-_\.]` | `go_class_unicode_001` | `c7c115701e1f2603` | Open |
| 2093 | 1.47× | 3,370 | 2,290 | `a_run_256` | `[^a-zA-Z0-9+=,.@_-]` | `go_class_unicode_001` | `e42c47f79203529f` | Open |
| 2094 | 1.47× | 3,370 | 2,290 | `a_run_256` | `[^a-zA-Z_\-0-9\.;=]` | `go_class_unicode_001` | `8f7d5279280f89b5` | Open |
| 2095 | 1.47× | 3,370 | 2,290 | `a_run_256` | `[^0-9A-Fa-f]` | `go_class_unicode_002` | `e747efc9c8adfa61` | Open |
| 2096 | 1.47× | 3,370 | 2,290 | `a_run_256` | `[^.a-zA-Z0-9_-]` | `go_class_unicode_002` | `e881f0a0c7da14e3` | Open |
| 2097 | 1.47× | 3,827 | 2,603 | `space_run` | `quarantine_non_executables_on_write requires detect_non_executables_on_write` | `go_literal_ascii_000` | `670a9504c70a70a0` | Open |
| 2098 | 1.47× | 3,825 | 2,603 | `literal_dense` | `was not provisioned using batch mode, and cannot be read by this data source` | `go_literal_ascii_001` | `ebde7262843f23e1` | Open |
| 2099 | 1.47× | 3,357 | 2,290 | `a_run_256` | `[\u0000-\u0008\u000A-\u001F\u0100-\uFFFF]` | `dotnet_class_unicode_000` | `b094722d3023f481` | Open |
| 2100 | 1.47× | 3,357 | 2,290 | `a_run_256` | `[^\x09\x0A\x0D\u0020-\uD7FF\uE000-\uFFFD]` | `dotnet_class_unicode_000` | `cfced97f146c237d` | Open |
| 2101 | 1.47× | 32,199 | 21,972 | `ascii_prose` | `(?i)exit (?:code\|status) (\d+)` | `go_alternation_unicode_000` | `396561aa2ca4454f` | Open |
| 2102 | 1.47× | 3,373 | 2,302 | `a_run_256` | `[^(\w/.)]` | `go_class_unicode_000` | `067d2c2436983bb2` | Open |
| 2103 | 1.47× | 3,373 | 2,302 | `a_run_256` | `[^\w@%+=:,./-]` | `go_class_unicode_001` | `a963827a8ee9bcb9` | Open |
| 2104 | 1.46× | 3,816 | 2,612 | `newline_run` | `api error NoSuchBucket: The specified bucket does not exist` | `go_literal_ascii_001` | `c9917dd4e8abf849` | Open |
| 2105 | 1.46× | 3,816 | 2,612 | `zero_run` | `api error NoSuchBucket: The specified bucket does not exist` | `go_literal_ascii_001` | `c9917dd4e8abf849` | Open |
| 2106 | 1.46× | 11,915 | 8,163 | `unicode_prose` | `[/\\<>:"\|?*]` | `go_class_ascii_000` | `259b11fbabe26365` | Open |
| 2107 | 1.46× | 11,915 | 8,163 | `unicode_prose` | `[&\|<>()^%!"]` | `go_class_ascii_000` | `288ff79f097b11ea` | Open |
| 2108 | 1.46× | 11,915 | 8,163 | `unicode_prose` | `[\\/:"<>\|?*]` | `go_class_ascii_000` | `31010c4420bc2685` | Open |
| 2109 | 1.46× | 11,759 | 8,059 | `ascii_prose` | `[&\|<>()^%!"]` | `go_class_ascii_000` | `288ff79f097b11ea` | Open |
| 2110 | 1.46× | 1,116 | 765 | `pattern_text` | `(?<extendedId>.*?)/providers/microsoft.security.*?` | `dotnet_repeat_unicode_001` | `2c81a3efa18feedd` | Open |
| 2111 | 1.46× | 4,257 | 2,919 | `newline_run` | `class="([^"]*)"\|class='([^']*)'` | `go_alternation_unicode_002` | `66fce3ca076a7b90` | Open |
| 2112 | 1.46× | 4,257 | 2,919 | `space_run` | `class="([^"]*)"\|class='([^']*)'` | `go_alternation_unicode_002` | `66fce3ca076a7b90` | Open |
| 2113 | 1.46× | 4,257 | 2,919 | `zero_run` | `class="([^"]*)"\|class='([^']*)'` | `go_alternation_unicode_002` | `66fce3ca076a7b90` | Open |
| 2114 | 1.46× | 13,959 | 9,588 | `newline_run` | `(?i)mutually exclusive\|conflicting` | `go_alternation_unicode_002` | `107bcd072cc92f93` | Open |
| 2115 | 1.46× | 13,959 | 9,588 | `zero_run` | `(?i)mutually exclusive\|conflicting` | `go_alternation_unicode_002` | `107bcd072cc92f93` | Open |
| 2116 | 1.46× | 1,392,439 | 956,724 | `a_run_65536` | `Commit Hash: (<developer build>)\|([0-9a-fA-F]{40})` | `dotnet_alternation_ascii_000` | `e9a85a6250d8c3de` | Open |
| 2117 | 1.46× | 174,213 | 119,703 | `zero_run` | `Commit Hash: (<developer build>)\|([0-9a-fA-F]{40})` | `dotnet_alternation_ascii_000` | `e9a85a6250d8c3de` | Open |
| 2118 | 1.46× | 13,953 | 9,588 | `space_run` | `(?i)mutually exclusive\|conflicting` | `go_alternation_unicode_002` | `107bcd072cc92f93` | Open |
| 2119 | 1.45× | 86,839 | 59,700 | `a_run_4096` | `Commit Hash: (<developer build>)\|([0-9a-fA-F]{40})` | `dotnet_alternation_ascii_000` | `e9a85a6250d8c3de` | Open |
| 2120 | 1.45× | 765 | 526 | `pattern_text` | `^(.*?url)=(.*?)(?:;\|$)` | `dotnet_alternation_unicode_anchored_000` | `f75a9fc82e37bde6` | Open |
| 2121 | 1.45× | 3,897 | 2,681 | `literal_sparse` | `api error NoSuchBucket: The specified bucket does not exist` | `go_literal_ascii_001` | `c9917dd4e8abf849` | Open |
| 2122 | 1.45× | 2,585 | 1,779 | `pattern_text` | `Cannot modify allocated ranges in CreateConnection. Please use UpdateConnection` | `go_class_unicode_000` | `d40fc9cfd4d64c20` | Open |
| 2123 | 1.45× | 3,792 | 2,612 | `space_run` | `api error NoSuchBucket: The specified bucket does not exist` | `go_literal_ascii_001` | `c9917dd4e8abf849` | Open |
| 2124 | 1.45× | 607 | 420 | `pattern_text` | `(?:\/labs\/)([^\/]+){1}` | `dotnet_repeat_unicode_003` | `ca19b02afd5f4a95` | Open |
| 2125 | 1.44× | 92,196 | 63,837 | `literal_sparse` | `(?:\[?[SsEe]\d{2,4}){1,2}\]?` | `dotnet_nested_repeat_unicode_000` | `aaa750dbf1b47004` | Open |
| 2126 | 1.44× | 32,248 | 22,338 | `unicode_prose` | `(homepage.txt)\|(download.txt)` | `dotnet_alternation_unicode_001` | `92d7fbb76878e921` | Open |
| 2127 | 1.44× | 7,183 | 4,980 | `a_run_4096` | `(ttl\|hlim)=(\d+)` | `go_alternation_unicode_000` | `1dad0241bc6bd229` | Open |
| 2128 | 1.44× | 5,239 | 3,636 | `a_run_256` | `Commit Hash: (<developer build>)\|([0-9a-fA-F]{40})` | `dotnet_alternation_ascii_000` | `e9a85a6250d8c3de` | Open |
| 2129 | 1.44× | 7,179 | 4,989 | `a_run_4096` | `[\(\[\{]REQ(UEST(ED)?)?[\)\]\}]` | `dotnet_nested_repeat_ascii_000` | `3e9da2787baf0bc0` | Open |
| 2130 | 1.44× | 976 | 679 | `pattern_text` | `(ttl\|hlim)=(\d+)` | `go_alternation_unicode_000` | `1dad0241bc6bd229` | Open |
| 2131 | 1.44× | 319,551 | 222,526 | `alternating` | `(?:^\|[^A-Za-z0-9+/])(?:[A-Za-z0-9+/]{40,}={0,2})(?:$\|[^A-Za-z0-9+/=])` | `go_alternation_unicode_anchored_003` | `bb1537ecc0e0ba3b` | Open |
| 2132 | 1.44× | 6,617 | 4,608 | `pattern_text` | `[A-Za-z0-9\-_/:\.]*` | `dotnet_repeat_ascii_000` | `9663ab6b3b7d6300` | Open |
| 2133 | 1.44× | 795 | 554 | `pattern_text` | `-\d+\.jpg($\|\?)` | `dotnet_alternation_unicode_anchored_001` | `ae73f3f1ffae2f6e` | Open |
| 2134 | 1.43× | 198 | 138 | `empty` | `(ttl\|hlim)=(\d+)` | `go_alternation_unicode_000` | `1dad0241bc6bd229` | Open |
| 2135 | 1.43× | 1,977 | 1,378 | `pattern_text` | `(?:\s\|^\|\(\|\[\|\"\|\')([A-Z]{1,10}-[1-9][0-9]*)(?:\s\|$\|\)\|\]\|:\|\.(\s\|$)\|\"\|\'\|,)` | `go_alternation_unicode_anchored_004` | `46ab9497f8261503` | Open |
| 2136 | 1.43× | 31,472 | 21,972 | `ascii_prose` | `(?i)\b(?:is\|type):(?:pr\|pull-?request)\b` | `go_alternation_unicode_anchored_003` | `5ebf1ac775da4d7c` | Open |
| 2137 | 1.43× | 3,733 | 2,612 | `newline_run` | `new size_in_gib should be greater than the existing one` | `go_literal_ascii_000` | `420f378fe2a2330e` | Open |
| 2138 | 1.43× | 3,733 | 2,612 | `zero_run` | `new size_in_gib should be greater than the existing one` | `go_literal_ascii_000` | `420f378fe2a2330e` | Open |
| 2139 | 1.42× | 1,579 | 1,111 | `pattern_text` | `(?i)exit (?:code\|status) (\d+)` | `go_alternation_unicode_000` | `396561aa2ca4454f` | Open |
| 2140 | 1.42× | 3,709 | 2,612 | `literal_sparse` | `new size_in_gib should be greater than the existing one` | `go_literal_ascii_000` | `420f378fe2a2330e` | Open |
| 2141 | 1.42× | 721,034 | 508,224 | `a_run_65536` | `^(?<title>.+?)(?:\W\|_.)?[\(\[]?(?<year>\d{4})[\]\)]?` | `dotnet_alternation_unicode_anchored_000` | `586f14af93a01bec` | Open |
| 2142 | 1.42× | 721,027 | 508,222 | `a_run_65536` | `(.+)\b\d{4}(\.\d{2}\.\d{2})?\b` | `dotnet_nested_repeat_unicode_anchored_000` | `26ff791837ea00a9` | Open |
| 2143 | 1.42× | 720,959 | 508,222 | `a_run_65536` | `\d+(\.*\d+)+` | `dotnet_nested_repeat_unicode_000` | `9320bebec733d35b` | Open |
| 2144 | 1.42× | 720,957 | 508,222 | `a_run_65536` | `(\d+)(?:[-–—](\d+))?` | `dotnet_nested_repeat_unicode_000` | `4da12a10275daad6` | Open |
| 2145 | 1.42× | 720,940 | 508,222 | `a_run_65536` | `(\d+)\s*(pi\|e)` | `dotnet_alternation_unicode_000` | `03cf6aa9b968cf2f` | Open |
| 2146 | 1.42× | 720,940 | 508,222 | `a_run_65536` | `\d+[\.:/]\d+` | `dotnet_repeat_unicode_001` | `497f7e4418b26022` | Open |
| 2147 | 1.42× | 720,940 | 508,222 | `a_run_65536` | `(?i)(?:^\|[^\w:.])(\d+[ \t]+(?:failed\|failures?\|errors?\|warnings?\|problems?))\b` | `go_alternation_unicode_anchored_003` | `f1361f988f22f0c0` | Open |
| 2148 | 1.42× | 720,940 | 508,222 | `a_run_65536` | `\d.\d.\d` | `go_class_unicode_000` | `159699df8dc05d55` | Open |
| 2149 | 1.42× | 720,937 | 508,222 | `a_run_65536` | `\b\d{4}[-\s]?\d{4}[-\s]?\d{4}[-\s]?\d{4}\b` | `dotnet_repeat_unicode_anchored_003` | `f2c0371ddd5cbc30` | Open |
| 2150 | 1.42× | 46,272 | 32,628 | `alternating` | `(?i)\b(?:is\|type):(?:pr\|pull-?request)\b` | `go_alternation_unicode_anchored_003` | `5ebf1ac775da4d7c` | Open |
| 2151 | 1.42× | 3,704 | 2,612 | `space_run` | `new size_in_gib should be greater than the existing one` | `go_literal_ascii_000` | `420f378fe2a2330e` | Open |
| 2152 | 1.42× | 1,104 | 779 | `a_run_4096` | `(?i)<svg` | `go_class_unicode_000` | `a257a3eed62dd954` | Open |
| 2153 | 1.42× | 90,332 | 63,808 | `space_run` | `^(?<title>.+?)[-_. ]+?[\(\[]?(?<year>\d{4})[\]\)]?` | `dotnet_repeat_unicode_anchored_000` | `384ad8c434d5fadd` | Open |
| 2154 | 1.42× | 995 | 703 | `ascii_prose` | `^[a-zA-Z0-9\.\-\s\+\(\)]+$` | `dotnet_repeat_unicode_anchored_001` | `8d36e1df54d555b2` | Open |
| 2155 | 1.42× | 634 | 448 | `a_run_256` | `name="(?<name>[^"]+)"` | `dotnet_repeat_unicode_003` | `0e4ebaa0d8cb8243` | Open |
| 2156 | 1.41× | 5,087 | 3,596 | `literal_sparse` | `\s*nameserver\s+(?<address>.*)` | `dotnet_repeat_unicode_002` | `1737555df0523ad8` | Open |
| 2157 | 1.41× | 90,250 | 63,808 | `space_run` | `^(?<title>.+?)(?:\W\|_.)?[\(\[]?(?<year>\d{4})[\]\)]?` | `dotnet_alternation_unicode_anchored_000` | `586f14af93a01bec` | Open |
| 2158 | 1.41× | 90,243 | 63,806 | `space_run` | `(.+)\b\d{4}(\.\d{2}\.\d{2})?\b` | `dotnet_nested_repeat_unicode_anchored_000` | `26ff791837ea00a9` | Open |
| 2159 | 1.41× | 31,073 | 21,972 | `ascii_prose` | `(?i)mutually exclusive\|conflicting` | `go_alternation_unicode_002` | `107bcd072cc92f93` | Open |
| 2160 | 1.41× | 90,232 | 63,806 | `literal_dense` | `(?:\[?[SsEe]\d{2,4}){1,2}\]?` | `dotnet_nested_repeat_unicode_000` | `aaa750dbf1b47004` | Open |
| 2161 | 1.41× | 90,305 | 63,858 | `literal_sparse` | `^(?<title>.+?)(?:\W\|_.)?[\(\[]?(?<year>\d{4})[\]\)]?` | `dotnet_alternation_unicode_anchored_000` | `586f14af93a01bec` | Open |
| 2162 | 1.41× | 90,298 | 63,856 | `literal_sparse` | `(.+)\b\d{4}(\.\d{2}\.\d{2})?\b` | `dotnet_nested_repeat_unicode_anchored_000` | `26ff791837ea00a9` | Open |
| 2163 | 1.41× | 90,228 | 63,828 | `literal_dense` | `^(?<title>.+?)(?:\W\|_.)?[\(\[]?(?<year>\d{4})[\]\)]?` | `dotnet_alternation_unicode_anchored_000` | `586f14af93a01bec` | Open |
| 2164 | 1.41× | 90,221 | 63,826 | `literal_dense` | `(.+)\b\d{4}(\.\d{2}\.\d{2})?\b` | `dotnet_nested_repeat_unicode_anchored_000` | `26ff791837ea00a9` | Open |
| 2165 | 1.41× | 31,465 | 22,260 | `unicode_prose` | `(?i)mutually exclusive\|conflicting` | `go_alternation_unicode_002` | `107bcd072cc92f93` | Open |
| 2166 | 1.41× | 90,175 | 63,806 | `newline_run` | `\d+(\.*\d+)+` | `dotnet_nested_repeat_unicode_000` | `9320bebec733d35b` | Open |
| 2167 | 1.41× | 90,175 | 63,806 | `space_run` | `\d+(\.*\d+)+` | `dotnet_nested_repeat_unicode_000` | `9320bebec733d35b` | Open |
| 2168 | 1.41× | 90,173 | 63,806 | `newline_run` | `(\d+)(?:[-–—](\d+))?` | `dotnet_nested_repeat_unicode_000` | `4da12a10275daad6` | Open |
| 2169 | 1.41× | 90,173 | 63,806 | `space_run` | `(\d+)(?:[-–—](\d+))?` | `dotnet_nested_repeat_unicode_000` | `4da12a10275daad6` | Open |
| 2170 | 1.41× | 90,168 | 63,806 | `zero_run` | `\s*?([\d\.]+)\s*?([^\d\s\.]+)\s*?` | `dotnet_repeat_unicode_001` | `2f3bac3443f3262a` | Open |
| 2171 | 1.41× | 90,230 | 63,856 | `literal_sparse` | `\d+(\.*\d+)+` | `dotnet_nested_repeat_unicode_000` | `9320bebec733d35b` | Open |
| 2172 | 1.41× | 90,158 | 63,806 | `newline_run` | `(?<id>\S+)(?<version>.*)` | `dotnet_repeat_unicode_000` | `569f8331d783377c` | Open |
| 2173 | 1.41× | 90,228 | 63,856 | `literal_sparse` | `(\d+)(?:[-–—](\d+))?` | `dotnet_nested_repeat_unicode_000` | `4da12a10275daad6` | Open |
| 2174 | 1.41× | 90,244 | 63,868 | `literal_sparse` | `(?i)(?:^\|[^\w:.])(\d+[ \t]+(?:failed\|failures?\|errors?\|warnings?\|problems?))\b` | `go_alternation_unicode_anchored_003` | `f1361f988f22f0c0` | Open |
| 2175 | 1.41× | 90,156 | 63,806 | `literal_dense` | `(\d+)\s*(pi\|e)` | `dotnet_alternation_unicode_000` | `03cf6aa9b968cf2f` | Open |
| 2176 | 1.41× | 90,156 | 63,806 | `newline_run` | `(\d+)\s*(pi\|e)` | `dotnet_alternation_unicode_000` | `03cf6aa9b968cf2f` | Open |
| 2177 | 1.41× | 90,156 | 63,806 | `space_run` | `(\d+)\s*(pi\|e)` | `dotnet_alternation_unicode_000` | `03cf6aa9b968cf2f` | Open |
| 2178 | 1.41× | 90,156 | 63,806 | `newline_run` | `\d+[\.:/]\d+` | `dotnet_repeat_unicode_001` | `497f7e4418b26022` | Open |
| 2179 | 1.41× | 90,156 | 63,806 | `space_run` | `\d+[\.:/]\d+` | `dotnet_repeat_unicode_001` | `497f7e4418b26022` | Open |
| 2180 | 1.41× | 90,156 | 63,806 | `literal_dense` | `(?i)(?:^\|[^\w:.])(\d+[ \t]+(?:failed\|failures?\|errors?\|warnings?\|problems?))\b` | `go_alternation_unicode_anchored_003` | `f1361f988f22f0c0` | Open |
| 2181 | 1.41× | 90,156 | 63,806 | `newline_run` | `(?i)(?:^\|[^\w:.])(\d+[ \t]+(?:failed\|failures?\|errors?\|warnings?\|problems?))\b` | `go_alternation_unicode_anchored_003` | `f1361f988f22f0c0` | Open |
| 2182 | 1.41× | 90,156 | 63,806 | `space_run` | `(?i)(?:^\|[^\w:.])(\d+[ \t]+(?:failed\|failures?\|errors?\|warnings?\|problems?))\b` | `go_alternation_unicode_anchored_003` | `f1361f988f22f0c0` | Open |
| 2183 | 1.41× | 90,156 | 63,806 | `newline_run` | `\d.\d.\d` | `go_class_unicode_000` | `159699df8dc05d55` | Open |
| 2184 | 1.41× | 90,156 | 63,806 | `space_run` | `\d.\d.\d` | `go_class_unicode_000` | `159699df8dc05d55` | Open |
| 2185 | 1.41× | 90,153 | 63,806 | `newline_run` | `\b\d{4}[-\s]?\d{4}[-\s]?\d{4}[-\s]?\d{4}\b` | `dotnet_repeat_unicode_anchored_003` | `f2c0371ddd5cbc30` | Open |
| 2186 | 1.41× | 90,153 | 63,806 | `space_run` | `\b\d{4}[-\s]?\d{4}[-\s]?\d{4}[-\s]?\d{4}\b` | `dotnet_repeat_unicode_anchored_003` | `f2c0371ddd5cbc30` | Open |
| 2187 | 1.41× | 90,211 | 63,856 | `literal_sparse` | `\d+[\.:/]\d+` | `dotnet_repeat_unicode_001` | `497f7e4418b26022` | Open |
| 2188 | 1.41× | 90,211 | 63,856 | `literal_sparse` | `\d.\d.\d` | `go_class_unicode_000` | `159699df8dc05d55` | Open |
| 2189 | 1.41× | 90,208 | 63,856 | `literal_sparse` | `\b\d{4}[-\s]?\d{4}[-\s]?\d{4}[-\s]?\d{4}\b` | `dotnet_repeat_unicode_anchored_003` | `f2c0371ddd5cbc30` | Open |
| 2190 | 1.41× | 90,153 | 63,826 | `literal_dense` | `\d+(\.*\d+)+` | `dotnet_nested_repeat_unicode_000` | `9320bebec733d35b` | Open |
| 2191 | 1.41× | 90,151 | 63,826 | `literal_dense` | `(\d+)(?:[-–—](\d+))?` | `dotnet_nested_repeat_unicode_000` | `4da12a10275daad6` | Open |
| 2192 | 1.41× | 90,178 | 63,857 | `literal_sparse` | `(\d+)\s*(pi\|e)` | `dotnet_alternation_unicode_000` | `03cf6aa9b968cf2f` | Open |
| 2193 | 1.41× | 90,134 | 63,826 | `literal_dense` | `\d+[\.:/]\d+` | `dotnet_repeat_unicode_001` | `497f7e4418b26022` | Open |
| 2194 | 1.41× | 90,134 | 63,826 | `literal_dense` | `\d.\d.\d` | `go_class_unicode_000` | `159699df8dc05d55` | Open |
| 2195 | 1.41× | 90,131 | 63,826 | `literal_dense` | `\b\d{4}[-\s]?\d{4}[-\s]?\d{4}[-\s]?\d{4}\b` | `dotnet_repeat_unicode_anchored_003` | `f2c0371ddd5cbc30` | Open |
| 2196 | 1.41× | 1,042 | 738 | `pattern_text` | `(?i)\b((UNRATED))\b` | `go_class_ascii_anchored_000` | `05bdade111ad204b` | Open |
| 2197 | 1.41× | 1,362 | 965 | `pattern_text` | `\b[GTKP]?B\b` | `dotnet_repeat_ascii_anchored_001` | `720c90407a94ee04` | Open |
| 2198 | 1.41× | 892 | 632 | `zero_run` | `^[0-9a-f]{40}:(?:internal\|tests\|docs)/[^:]+:generic-api-key:[1-9][0-9]*$` | `go_alternation_unicode_anchored_001` | `f8dba3076e3eb69f` | Open |
| 2199 | 1.41× | 3,686 | 2,612 | `literal_dense` | `Copyright \(C\) YEAR by AUTHOR EMAIL` | `go_literal_ascii_000` | `7053f7c5db5fe225` | Open |
| 2200 | 1.41× | 90,109 | 63,868 | `literal_sparse` | `(?i)(?:^\|\s)MINVALUE\s+(-?\d+)` | `go_alternation_unicode_anchored_003` | `5eb3ad6697009b00` | Open |
| 2201 | 1.41× | 31,579 | 22,401 | `ascii_prose` | `(?i)\b((rus\.eng\|ita\.eng))\b` | `go_alternation_unicode_anchored_002` | `ba93102837455df6` | Open |
| 2202 | 1.41× | 45,194 | 32,064 | `a_run_4096` | `^(?<title>.+?)(?:\W\|_.)?[\(\[]?(?<year>\d{4})[\]\)]?` | `dotnet_alternation_unicode_anchored_000` | `586f14af93a01bec` | Open |
| 2203 | 1.41× | 45,187 | 32,062 | `a_run_4096` | `(.+)\b\d{4}(\.\d{2}\.\d{2})?\b` | `dotnet_nested_repeat_unicode_anchored_000` | `26ff791837ea00a9` | Open |
| 2204 | 1.41× | 607 | 431 | `pattern_text` | `(?:\/users\/)([^\/]+){1}` | `dotnet_repeat_unicode_003` | `cb433ca82422228b` | Open |
| 2205 | 1.41× | 5,051 | 3,587 | `newline_run` | `[/\\<>:"\|?*]` | `go_class_ascii_000` | `259b11fbabe26365` | Open |
| 2206 | 1.41× | 5,051 | 3,587 | `space_run` | `[/\\<>:"\|?*]` | `go_class_ascii_000` | `259b11fbabe26365` | Open |
| 2207 | 1.41× | 5,051 | 3,587 | `zero_run` | `[/\\<>:"\|?*]` | `go_class_ascii_000` | `259b11fbabe26365` | Open |
| 2208 | 1.41× | 5,051 | 3,587 | `newline_run` | `[&\|<>()^%!"]` | `go_class_ascii_000` | `288ff79f097b11ea` | Open |
| 2209 | 1.41× | 5,051 | 3,587 | `space_run` | `[&\|<>()^%!"]` | `go_class_ascii_000` | `288ff79f097b11ea` | Open |
| 2210 | 1.41× | 5,051 | 3,587 | `zero_run` | `[&\|<>()^%!"]` | `go_class_ascii_000` | `288ff79f097b11ea` | Open |
| 2211 | 1.41× | 5,051 | 3,587 | `newline_run` | `[\\/:"<>\|?*]` | `go_class_ascii_000` | `31010c4420bc2685` | Open |
| 2212 | 1.41× | 5,051 | 3,587 | `space_run` | `[\\/:"<>\|?*]` | `go_class_ascii_000` | `31010c4420bc2685` | Open |
| 2213 | 1.41× | 5,051 | 3,587 | `zero_run` | `[\\/:"<>\|?*]` | `go_class_ascii_000` | `31010c4420bc2685` | Open |
| 2214 | 1.41× | 90,165 | 64,062 | `literal_dense` | `\b(?:Partita\s*IVA\|P\.?\s?IVA\|C\.?F\.?)\s*[:#]?\s*\d{11}\b` | `go_alternation_unicode_anchored_003` | `dd6671dfffcac58d` | Open |
| 2215 | 1.41× | 45,119 | 32,062 | `a_run_4096` | `\d+(\.*\d+)+` | `dotnet_nested_repeat_unicode_000` | `9320bebec733d35b` | Open |
| 2216 | 1.41× | 45,117 | 32,062 | `a_run_4096` | `(\d+)(?:[-–—](\d+))?` | `dotnet_nested_repeat_unicode_000` | `4da12a10275daad6` | Open |
| 2217 | 1.41× | 45,100 | 32,062 | `a_run_4096` | `(\d+)\s*(pi\|e)` | `dotnet_alternation_unicode_000` | `03cf6aa9b968cf2f` | Open |
| 2218 | 1.41× | 45,100 | 32,062 | `a_run_4096` | `\d+[\.:/]\d+` | `dotnet_repeat_unicode_001` | `497f7e4418b26022` | Open |
| 2219 | 1.41× | 45,100 | 32,062 | `a_run_4096` | `(?i)(?:^\|[^\w:.])(\d+[ \t]+(?:failed\|failures?\|errors?\|warnings?\|problems?))\b` | `go_alternation_unicode_anchored_003` | `f1361f988f22f0c0` | Open |
| 2220 | 1.41× | 45,100 | 32,062 | `a_run_4096` | `\d.\d.\d` | `go_class_unicode_000` | `159699df8dc05d55` | Open |
| 2221 | 1.41× | 467 | 332 | `pattern_text` | `\[(\d{4})\]$` | `dotnet_repeat_unicode_anchored_004` | `ffa60dc928fe0812` | Open |
| 2222 | 1.41× | 45,097 | 32,062 | `a_run_4096` | `\b\d{4}[-\s]?\d{4}[-\s]?\d{4}[-\s]?\d{4}\b` | `dotnet_repeat_unicode_anchored_003` | `f2c0371ddd5cbc30` | Open |
| 2223 | 1.41× | 90,089 | 64,051 | `literal_dense` | `HIDRATORRENTS\.ORG\|\[?Erai-raws\]?\|\[?Anime Time\]?\|COMANDO4K\.COM\|COMANDO\.TO\|VEMTORRENT\.COM\|VACATORRENT\.COM` | `dotnet_alternation_ascii_000` | `275c16a2c32de408` | Open |
| 2224 | 1.41× | 194 | 138 | `empty` | `[\(\[\{]REQ(UEST(ED)?)?[\)\]\}]` | `dotnet_nested_repeat_ascii_000` | `3e9da2787baf0bc0` | Open |
| 2225 | 1.41× | 3,671 | 2,612 | `newline_run` | `An argument named "unexpected_attr" is not expected here` | `go_literal_ascii_000` | `63868ee19035a948` | Open |
| 2226 | 1.41× | 3,671 | 2,612 | `zero_run` | `An argument named "unexpected_attr" is not expected here` | `go_literal_ascii_000` | `63868ee19035a948` | Open |
| 2227 | 1.41× | 1,831 | 1,303 | `pattern_text` | `(?i)[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}` | `go_nested_repeat_ascii_000` | `fbb0e012c98adec6` | Open |
| 2228 | 1.41× | 3,670 | 2,612 | `literal_sparse` | `` Conflicting `gzip_level` and `compression_codec` `` | `go_literal_ascii_000` | `3d1f2438fbfc0844` | Open |
| 2229 | 1.41× | 3,670 | 2,612 | `newline_run` | `` Conflicting `gzip_level` and `compression_codec` `` | `go_literal_ascii_000` | `3d1f2438fbfc0844` | Open |
| 2230 | 1.41× | 3,670 | 2,612 | `zero_run` | `` Conflicting `gzip_level` and `compression_codec` `` | `go_literal_ascii_000` | `3d1f2438fbfc0844` | Open |
| 2231 | 1.41× | 1,738 | 1,237 | `a_run_4096` | `(?i)\b((HC))\b` | `go_class_ascii_anchored_000` | `3f15eee5607b15d1` | Open |
| 2232 | 1.41× | 1,738 | 1,237 | `a_run_4096` | `(?i)\b(R([0-9]))\b` | `go_class_ascii_anchored_000` | `c97b9e1e82d7a372` | Open |
| 2233 | 1.40× | 955 | 680 | `pattern_text` | `\s*(?<name>.*) = "(?<value>.*)"` | `dotnet_repeat_unicode_001` | `b4be8385865d5d73` | Open |
| 2234 | 1.40× | 45,793 | 32,628 | `alternating` | `(?i)mutually exclusive\|conflicting` | `go_alternation_unicode_002` | `107bcd072cc92f93` | Open |
| 2235 | 1.40× | 103,872 | 74,100 | `a_run_65536` | `(?i)\b(?:is\|type):(?:pr\|pull-?request)\b` | `go_alternation_unicode_anchored_003` | `5ebf1ac775da4d7c` | Open |
| 2236 | 1.40× | 3,648 | 2,603 | `literal_dense` | `quarantine_non_executables_on_write requires detect_non_executables_on_write` | `go_literal_ascii_000` | `670a9504c70a70a0` | Open |
| 2237 | 1.40× | 3,658 | 2,612 | `space_run` | `An argument named "unexpected_attr" is not expected here` | `go_literal_ascii_000` | `63868ee19035a948` | Open |
| 2238 | 1.40× | 1,438 | 1,027 | `pattern_text` | `(?m)(^\|\n)\[exit_code\s*:\s*-?\d+\]` | `go_alternation_unicode_anchored_000` | `a7f3412962f40cd0` | Open |
| 2239 | 1.40× | 3,654 | 2,612 | `literal_sparse` | `VCL-only attributes not supported on Compute services` | `go_literal_ascii_000` | `18c738d21822c5c7` | Open |
| 2240 | 1.40× | 3,654 | 2,612 | `newline_run` | `VCL-only attributes not supported on Compute services` | `go_literal_ascii_000` | `18c738d21822c5c7` | Open |
| 2241 | 1.40× | 3,654 | 2,612 | `zero_run` | `VCL-only attributes not supported on Compute services` | `go_literal_ascii_000` | `18c738d21822c5c7` | Open |
| 2242 | 1.40× | 519,462 | 371,442 | `unicode_prose` | `\s*?([\d\.]+)\s*?([^\d\s\.]+)\s*?` | `dotnet_repeat_unicode_001` | `2f3bac3443f3262a` | Open |
| 2243 | 1.40× | 3,650 | 2,612 | `space_run` | `` Conflicting `gzip_level` and `compression_codec` `` | `go_literal_ascii_000` | `3d1f2438fbfc0844` | Open |
| 2244 | 1.40× | 89,134 | 63,868 | `literal_sparse` | `(?i)(?:^\|\s)MAXVALUE\s+(-?\d+)` | `go_alternation_unicode_anchored_003` | `c09b41d260789b3e` | Open |
| 2245 | 1.40× | 579 | 415 | `pattern_text` | `(?:\/images\/)([^\/]+){1}` | `dotnet_repeat_unicode_002` | `567536f0b26f3383` | Open |
| 2246 | 1.39× | 15,116 | 10,844 | `literal_sparse` | `(?i)\b(authorization\s*[:=]\s*)(?:Bearer\|Basic)\s+[^\s,;]+` | `go_alternation_unicode_anchored_002` | `e5b77ea1da66b6a7` | Open |
| 2247 | 1.39× | 103,105 | 74,100 | `a_run_65536` | `(?i)mutually exclusive\|conflicting` | `go_alternation_unicode_002` | `107bcd072cc92f93` | Open |
| 2248 | 1.39× | 1,948 | 1,400 | `pattern_text` | `(.*?)sb://(?<resourceType>\S+).servicebus.windows.net(.*?)EntityPath=(?<name>\S+)` | `dotnet_repeat_unicode_000` | `490f3c061b29974f` | Open |
| 2249 | 1.39× | 3,634 | 2,612 | `space_run` | `VCL-only attributes not supported on Compute services` | `go_literal_ascii_000` | `18c738d21822c5c7` | Open |
| 2250 | 1.39× | 1,459 | 1,049 | `pattern_text` | `(?:^\|\n)diff\s--git.*\s("?)b/(.*)` | `go_alternation_unicode_anchored_003` | `2f5e4eefadba8e5c` | Open |
| 2251 | 1.39× | 1,024 | 737 | `pattern_text` | `upgradeStatus = (\d)` | `go_class_unicode_000` | `e79d79279b60dc69` | Open |
| 2252 | 1.39× | 3,465 | 2,495 | `literal_sparse` | `(?i)\b((HC))\b` | `go_class_ascii_anchored_000` | `3f15eee5607b15d1` | Open |
| 2253 | 1.39× | 585,281 | 421,773 | `ascii_prose` | `(\.{1,2}\|/\|^\| )/` | `dotnet_alternation_ascii_anchored_000` | `e1cbc00e0dc97a21` | Open |
| 2254 | 1.39× | 502 | 362 | `a_run_4096` | `-$` | `go_assertion_ascii_anchored_001` | `07d01e07b497f174` | Open |
| 2255 | 1.39× | 898 | 648 | `pattern_text` | `\b(((?:19[0-9]\|20[0-9])[0-9]))\b` | `go_alternation_ascii_anchored_000` | `1477c669d73cf4e5` | Open |
| 2256 | 1.39× | 2,401 | 1,733 | `pattern_text` | `(?i)(user(name)?\|login)` | `go_alternation_unicode_000` | `7056ba48cf174518` | Open |
| 2257 | 1.39× | 85,612 | 61,805 | `literal_dense` | `(image/*\|audio/*\|video/*\|application/octet-stream\|multipart/form-data)` | `dotnet_alternation_ascii_000` | `99751256eaf34942` | Open |
| 2258 | 1.38× | 1,084 | 786 | `pattern_text` | `/capitulo-(\d+)(-al-(\d+))?` | `dotnet_nested_repeat_unicode_001` | `69c1fa65f827f205` | Open |
| 2259 | 1.38× | 4,234 | 3,071 | `literal_sparse` | `\<br[\s]{0,1}[\/]{0,1}\>` | `dotnet_repeat_unicode_anchored_003` | `dade2f72cee9935b` | Open |
| 2260 | 1.38× | 3,600 | 2,612 | `literal_sparse` | `Copyright \(C\) YEAR by AUTHOR EMAIL` | `go_literal_ascii_000` | `7053f7c5db5fe225` | Open |
| 2261 | 1.38× | 13,256 | 9,624 | `literal_sparse` | `(?i)\b(?:is\|type):(?:pr\|pull-?request)\b` | `go_alternation_unicode_anchored_003` | `5ebf1ac775da4d7c` | Open |
| 2262 | 1.38× | 3,596 | 2,612 | `literal_sparse` | `An argument named "unexpected_attr" is not expected here` | `go_literal_ascii_000` | `63868ee19035a948` | Open |
| 2263 | 1.38× | 3,594 | 2,612 | `literal_dense` | `new size_in_gib should be greater than the existing one` | `go_literal_ascii_000` | `420f378fe2a2330e` | Open |
| 2264 | 1.37× | 3,587 | 2,612 | `literal_sparse` | `When boot_configuration_database_protection is enabled` | `go_literal_ascii_000` | `66c7ab4017f6c3b9` | Open |
| 2265 | 1.37× | 3,587 | 2,612 | `newline_run` | `When boot_configuration_database_protection is enabled` | `go_literal_ascii_000` | `66c7ab4017f6c3b9` | Open |
| 2266 | 1.37× | 3,587 | 2,612 | `zero_run` | `When boot_configuration_database_protection is enabled` | `go_literal_ascii_000` | `66c7ab4017f6c3b9` | Open |
| 2267 | 1.37× | 204,670 | 149,118 | `ascii_prose` | `\d.\d.\d` | `go_class_unicode_000` | `159699df8dc05d55` | Open |
| 2268 | 1.37× | 3,582 | 2,612 | `literal_sparse` | `HLC upper bound delta -100 should be positive` | `go_literal_ascii_000` | `9b3c215d9e82bddd` | Open |
| 2269 | 1.37× | 3,582 | 2,612 | `newline_run` | `HLC upper bound delta -100 should be positive` | `go_literal_ascii_000` | `9b3c215d9e82bddd` | Open |
| 2270 | 1.37× | 13,135 | 9,588 | `newline_run` | `(ttl\|hlim)=(\d+)` | `go_alternation_unicode_000` | `1dad0241bc6bd229` | Open |
| 2271 | 1.37× | 13,135 | 9,588 | `space_run` | `(ttl\|hlim)=(\d+)` | `go_alternation_unicode_000` | `1dad0241bc6bd229` | Open |
| 2272 | 1.37× | 13,135 | 9,588 | `zero_run` | `(ttl\|hlim)=(\d+)` | `go_alternation_unicode_000` | `1dad0241bc6bd229` | Open |
| 2273 | 1.37× | 206,911 | 151,102 | `unicode_prose` | `(?:^\|[^A-Za-z0-9+/])(?:[A-Za-z0-9+/]{40,}={0,2})(?:$\|[^A-Za-z0-9+/=])` | `go_alternation_unicode_anchored_003` | `bb1537ecc0e0ba3b` | Open |
| 2274 | 1.37× | 13,131 | 9,597 | `literal_dense` | `[\(\[\{]REQ(UEST(ED)?)?[\)\]\}]` | `dotnet_nested_repeat_ascii_000` | `3e9da2787baf0bc0` | Open |
| 2275 | 1.37× | 13,131 | 9,597 | `newline_run` | `[\(\[\{]REQ(UEST(ED)?)?[\)\]\}]` | `dotnet_nested_repeat_ascii_000` | `3e9da2787baf0bc0` | Open |
| 2276 | 1.37× | 13,131 | 9,597 | `space_run` | `[\(\[\{]REQ(UEST(ED)?)?[\)\]\}]` | `dotnet_nested_repeat_ascii_000` | `3e9da2787baf0bc0` | Open |
| 2277 | 1.37× | 13,131 | 9,597 | `zero_run` | `[\(\[\{]REQ(UEST(ED)?)?[\)\]\}]` | `dotnet_nested_repeat_ascii_000` | `3e9da2787baf0bc0` | Open |
| 2278 | 1.37× | 758 | 554 | `pattern_text` | `(\d+(?:\.\d*)?\|\.\d+)e(-?\d+)` | `dotnet_nested_repeat_unicode_000` | `1f309b4ea95096f2` | Open |
| 2279 | 1.37× | 3,568 | 2,612 | `zero_run` | `HLC upper bound delta -100 should be positive` | `go_literal_ascii_000` | `9b3c215d9e82bddd` | Open |
| 2280 | 1.37× | 3,567 | 2,612 | `space_run` | `When boot_configuration_database_protection is enabled` | `go_literal_ascii_000` | `66c7ab4017f6c3b9` | Open |
| 2281 | 1.36× | 1,711 | 1,254 | `pattern_text` | `^((?<scheme>[^:/?#]+):)?(//(?<authority>[^/?#]*))?(?<path>[^?#]*)(\?(?<query>[^#]*))?(#(?<fragment>.*))?$` | `dotnet_nested_repeat_unicode_anchored_001` | `ef8a8737c5a36ca8` | Open |
| 2282 | 1.36× | 3,562 | 2,612 | `space_run` | `HLC upper bound delta -100 should be positive` | `go_literal_ascii_000` | `9b3c215d9e82bddd` | Open |
| 2283 | 1.36× | 13,062 | 9,588 | `newline_run` | `(?<full>\n    (?: [A-Za-z]: )? (?: [\\/][^\\/:*?""<>\|\s]+ )+       # drive-rooted or UNC-like\n  \|     [^\\/:*?""<>\|\s]+ (?: [\\/][^\\/:*?""<>\|\s]+ )+  # relati` … | `dotnet_nested_repeat_unicode_000` | `fe2139fd01086408` | Open |
| 2284 | 1.36× | 610 | 448 | `a_run_256` | `source[ ]*["]([^"]*)["]` | `dotnet_repeat_unicode_006` | `a7be8f73594ca7e3` | Open |
| 2285 | 1.36× | 3,432 | 2,523 | `pattern_text` | `\b(?<rawhd>TrollHD\|RawHD\|1080i[-_. ]HDTV\|Raw[-_. ]HD\|MPEG[-_. ]?2)\b` | `dotnet_alternation_ascii_anchored_000` | `d30f24e8e7e9f440` | Open |
| 2286 | 1.36× | 3,539 | 2,603 | `literal_sparse` | `Error: Insufficient destination_datasource blocks` | `go_literal_ascii_000` | `3fe6e2835cac8b56` | Open |
| 2287 | 1.36× | 3,539 | 2,603 | `newline_run` | `Error: Insufficient destination_datasource blocks` | `go_literal_ascii_000` | `3fe6e2835cac8b56` | Open |
| 2288 | 1.36× | 3,539 | 2,603 | `zero_run` | `Error: Insufficient destination_datasource blocks` | `go_literal_ascii_000` | `3fe6e2835cac8b56` | Open |
| 2289 | 1.36× | 3,542 | 2,612 | `literal_dense` | `VCL-only attributes not supported on Compute services` | `go_literal_ascii_000` | `18c738d21822c5c7` | Open |
| 2290 | 1.35× | 824 | 609 | `pattern_text` | `^\s*(((?<ORIGIN>(((\d+>)?[a-zA-Z]?:[^:]*)\|([^:]*))):)\|())(?<SUBCATEGORY>(()\|([^:]*? )))(?<CATEGORY>(error\|warning))( \s*(?<CODE>[^: ]*))?\s*:(?<TEXT>.*)$` | `dotnet_nested_repeat_unicode_anchored_001` | `c33522c12ef425ad` | Open |
| 2291 | 1.35× | 3,114 | 2,302 | `a_run_256` | `\s*?([\d\.]+)\s*?([^\d\s\.]+)\s*?` | `dotnet_repeat_unicode_001` | `2f3bac3443f3262a` | Open |
| 2292 | 1.35× | 3,519 | 2,603 | `space_run` | `Error: Insufficient destination_datasource blocks` | `go_literal_ascii_000` | `3fe6e2835cac8b56` | Open |
| 2293 | 1.35× | 2,216 | 1,642 | `a_run_4096` | `/\*!\s*bundlerFriendlyImports\s*\*/` | `dotnet_repeat_unicode_005` | `ccccfa7a524bc409` | Open |
| 2294 | 1.35× | 676 | 501 | `pattern_text` | `(?s)\[(ERROR\|WARN\|INFO)\] (.+)` | `go_alternation_unicode_001` | `86d381b94f660f7d` | Open |
| 2295 | 1.35× | 2,209 | 1,639 | `a_run_4096` | `class="([^"]*)"\|class='([^']*)'` | `go_alternation_unicode_002` | `66fce3ca076a7b90` | Open |
| 2296 | 1.34× | 577 | 429 | `pattern_text` | `(?:\/LabPlans\/)([^\/]+){1}` | `dotnet_repeat_unicode_003` | `afad898f68202788` | Open |
| 2297 | 1.34× | 3,513 | 2,612 | `newline_run` | `Copyright \(C\) YEAR by AUTHOR EMAIL` | `go_literal_ascii_000` | `7053f7c5db5fe225` | Open |
| 2298 | 1.34× | 3,513 | 2,612 | `zero_run` | `Copyright \(C\) YEAR by AUTHOR EMAIL` | `go_literal_ascii_000` | `7053f7c5db5fe225` | Open |
| 2299 | 1.34× | 679 | 505 | `pattern_text` | `\[(\d+(\+\d+)?)\s+из\s+(\d+(\+\d+)?)\]` | `dotnet_nested_repeat_unicode_000` | `df7f06610e63120a` | Open |
| 2300 | 1.34× | 4,776 | 3,554 | `pattern_text` | `(?m)^(Chunk ID: [0-9a-f]+\|Wall time: [\d.]+ seconds\|Process exited with code -?\d+\|Process running with session ID \d+\|Original token count: \d+)\s*$` | `go_alternation_unicode_anchored_002` | `78652b1f8975b75c` | Open |
| 2301 | 1.34× | 556 | 415 | `pattern_text` | `\%OPTION\:(?<name>[^\%]+)\%` | `dotnet_repeat_unicode_003` | `e4cfaba680d42a9f` | Open |
| 2302 | 1.34× | 3,499 | 2,612 | `literal_dense` | `` Conflicting `gzip_level` and `compression_codec` `` | `go_literal_ascii_000` | `3d1f2438fbfc0844` | Open |
| 2303 | 1.34× | 3,498 | 2,612 | `literal_dense` | `An argument named "unexpected_attr" is not expected here` | `go_literal_ascii_000` | `63868ee19035a948` | Open |
| 2304 | 1.34× | 936 | 699 | `pattern_text` | `\s*(.*?)\\|(.*?) = (.*?)\\|(.+)` | `dotnet_repeat_unicode_001` | `653c4d4355b7d3df` | Open |
| 2305 | 1.34× | 3,493 | 2,612 | `space_run` | `Copyright \(C\) YEAR by AUTHOR EMAIL` | `go_literal_ascii_000` | `7053f7c5db5fe225` | Open |
| 2306 | 1.34× | 14,496 | 10,844 | `literal_sparse` | `(?i)\btomorrow(?:[\s,]+(?:at){0,1}\s*\|[\s,]*\|$)` | `dotnet_alternation_unicode_anchored_001` | `d2b41366e5d5cd5d` | Open |
| 2307 | 1.34× | 835 | 625 | `pattern_text` | `\.(el\|fc\|rf)(\d*)` | `go_alternation_unicode_001` | `bc2c725cef7e7cbd` | Open |
| 2308 | 1.33× | 8,338 | 6,248 | `ascii_prose` | `already being monitored` | `go_literal_ascii_001` | `e1b970ad5ae93bff` | Open |
| 2309 | 1.33× | 3,484 | 2,612 | `literal_dense` | `HLC upper bound delta -100 should be positive` | `go_literal_ascii_000` | `9b3c215d9e82bddd` | Open |
| 2310 | 1.33× | 85,223 | 63,912 | `literal_dense` | `VPCOMPRESS[BWDQ]\|VCOMPRESSP[SD]\|VPEXPAND[BWDQ]\|VEXPANDP[SD]` | `go_alternation_ascii_000` | `ad004249a2357ff7` | Open |
| 2311 | 1.33× | 585 | 439 | `a_run_256` | `(srcset)\s*=\s*"(content/[^"]+)"` | `dotnet_repeat_unicode_001` | `dbcb4d778bf40bd1` | Open |
| 2312 | 1.33× | 720,961 | 541,097 | `a_run_65536` | `\w+[+-]?\d+.*$` | `dotnet_repeat_unicode_anchored_004` | `9ec4c21c308ae83d` | Open |
| 2313 | 1.33× | 8,309 | 6,248 | `ascii_prose` | `is not deployed on server` | `go_literal_ascii_001` | `c3a481bfdf109e3a` | Open |
| 2314 | 1.33× | 2,555 | 1,923 | `a_run_4096` | `[/\\<>:"\|?*]` | `go_class_ascii_000` | `259b11fbabe26365` | Open |
| 2315 | 1.33× | 2,555 | 1,923 | `a_run_4096` | `[&\|<>()^%!"]` | `go_class_ascii_000` | `288ff79f097b11ea` | Open |
| 2316 | 1.33× | 2,555 | 1,923 | `a_run_4096` | `[\\/:"<>\|?*]` | `go_class_ascii_000` | `31010c4420bc2685` | Open |
| 2317 | 1.33× | 480,214 | 361,576 | `unicode_prose` | `.* \| .* \| .*` | `go_alternation_unicode_002` | `b667ad2c419dd759` | Open |
| 2318 | 1.33× | 90,232 | 67,979 | `literal_sparse` | `\w+[+-]?\d+.*$` | `dotnet_repeat_unicode_anchored_004` | `9ec4c21c308ae83d` | Open |
| 2319 | 1.33× | 90,155 | 67,945 | `literal_dense` | `\w+[+-]?\d+.*$` | `dotnet_repeat_unicode_anchored_004` | `9ec4c21c308ae83d` | Open |
| 2320 | 1.33× | 29,131 | 21,972 | `ascii_prose` | `(ttl\|hlim)=(\d+)` | `go_alternation_unicode_000` | `1dad0241bc6bd229` | Open |
| 2321 | 1.33× | 29,503 | 22,260 | `unicode_prose` | `(ttl\|hlim)=(\d+)` | `go_alternation_unicode_000` | `1dad0241bc6bd229` | Open |
| 2322 | 1.33× | 29,127 | 21,981 | `ascii_prose` | `[\(\[\{]REQ(UEST(ED)?)?[\)\]\}]` | `dotnet_nested_repeat_ascii_000` | `3e9da2787baf0bc0` | Open |
| 2323 | 1.32× | 8,278 | 6,248 | `ascii_prose` | `in an environment group` | `go_literal_ascii_001` | `f242c184b99d4623` | Open |
| 2324 | 1.32× | 29,499 | 22,269 | `unicode_prose` | `[\(\[\{]REQ(UEST(ED)?)?[\)\]\}]` | `dotnet_nested_repeat_ascii_000` | `3e9da2787baf0bc0` | Open |
| 2325 | 1.32× | 3,450 | 2,612 | `literal_sparse` | `LaTeX Warning: There were undefined references` | `go_literal_ascii_000` | `98863f44f474fa40` | Open |
| 2326 | 1.32× | 3,450 | 2,612 | `newline_run` | `LaTeX Warning: There were undefined references` | `go_literal_ascii_000` | `98863f44f474fa40` | Open |
| 2327 | 1.32× | 3,450 | 2,612 | `zero_run` | `LaTeX Warning: There were undefined references` | `go_literal_ascii_000` | `98863f44f474fa40` | Open |
| 2328 | 1.32× | 3,447 | 2,612 | `literal_dense` | `When boot_configuration_database_protection is enabled` | `go_literal_ascii_000` | `66c7ab4017f6c3b9` | Open |
| 2329 | 1.32× | 45,121 | 34,217 | `a_run_4096` | `\w+[+-]?\d+.*$` | `dotnet_repeat_unicode_anchored_004` | `9ec4c21c308ae83d` | Open |
| 2330 | 1.32× | 14,316 | 10,864 | `literal_sparse` | `(?i)mutually exclusive\|conflicting` | `go_alternation_unicode_002` | `107bcd072cc92f93` | Open |
| 2331 | 1.32× | 917 | 696 | `pattern_text` | `\b_([A-Z0-9]+)\b` | `dotnet_repeat_ascii_anchored_001` | `88427cd7cf456f38` | Open |
| 2332 | 1.31× | 42,895 | 32,628 | `alternating` | `(ttl\|hlim)=(\d+)` | `go_alternation_unicode_000` | `1dad0241bc6bd229` | Open |
| 2333 | 1.31× | 42,891 | 32,637 | `alternating` | `[\(\[\{]REQ(UEST(ED)?)?[\)\]\}]` | `dotnet_nested_repeat_ascii_000` | `3e9da2787baf0bc0` | Open |
| 2334 | 1.31× | 4,260 | 3,244 | `pattern_text` | `(?i)(sk-[a-zA-Z0-9]{8,}\|sk_live_[a-zA-Z0-9]+\|Bearer\s+[a-zA-Z0-9._\-]+\|(?:key\|token)=[a-zA-Z0-9._\-]+)` | `go_alternation_unicode_000` | `bae33f2877b4e2f1` | Open |
| 2335 | 1.31× | 3,430 | 2,612 | `space_run` | `LaTeX Warning: There were undefined references` | `go_literal_ascii_000` | `98863f44f474fa40` | Open |
| 2336 | 1.31× | 577 | 440 | `pattern_text` | `(?:\/schedules\/)([^\/]+){1}` | `dotnet_repeat_unicode_003` | `f08967fbb5ea241d` | Open |
| 2337 | 1.31× | 3,412 | 2,603 | `literal_dense` | `Error: Insufficient destination_datasource blocks` | `go_literal_ascii_000` | `3fe6e2835cac8b56` | Open |
| 2338 | 1.31× | 29,128 | 22,260 | `unicode_prose` | `(?<full>\n    (?: [A-Za-z]: )? (?: [\\/][^\\/:*?""<>\|\s]+ )+       # drive-rooted or UNC-like\n  \|     [^\\/:*?""<>\|\s]+ (?: [\\/][^\\/:*?""<>\|\s]+ )+  # relati` … | `dotnet_nested_repeat_unicode_000` | `fe2139fd01086408` | Open |
| 2339 | 1.31× | 2,155 | 1,648 | `a_run_4096` | `torrents\.php\?id=([0-9]+)` | `dotnet_repeat_ascii_000` | `d78f03e70ebd1ad7` | Open |
| 2340 | 1.31× | 42,664 | 32,628 | `alternating` | `(?<full>\n    (?: [A-Za-z]: )? (?: [\\/][^\\/:*?""<>\|\s]+ )+       # drive-rooted or UNC-like\n  \|     [^\\/:*?""<>\|\s]+ (?: [\\/][^\\/:*?""<>\|\s]+ )+  # relati` … | `dotnet_nested_repeat_unicode_000` | `fe2139fd01086408` | Open |
| 2341 | 1.31× | 1,965 | 1,504 | `literal_sparse` | `\bS\d{1,2}(?:E\d{1,2})?\b` | `dotnet_nested_repeat_unicode_anchored_001` | `4916dd9f449f7948` | Open |
| 2342 | 1.31× | 3,411 | 2,612 | `literal_sparse` | `Invalid Solution Checker Rule Override` | `go_literal_ascii_001` | `ca0ee3906a41fcd6` | Open |
| 2343 | 1.31× | 3,411 | 2,612 | `newline_run` | `Invalid Solution Checker Rule Override` | `go_literal_ascii_001` | `ca0ee3906a41fcd6` | Open |
| 2344 | 1.31× | 3,411 | 2,612 | `zero_run` | `Invalid Solution Checker Rule Override` | `go_literal_ascii_001` | `ca0ee3906a41fcd6` | Open |
| 2345 | 1.31× | 38,072 | 29,164 | `ascii_prose` | `(?i)(sk-[a-zA-Z0-9]{8,}\|sk_live_[a-zA-Z0-9]+\|Bearer\s+[a-zA-Z0-9._\-]+\|(?:key\|token)=[a-zA-Z0-9._\-]+)` | `go_alternation_unicode_000` | `bae33f2877b4e2f1` | Open |
| 2346 | 1.31× | 96,728 | 74,100 | `a_run_65536` | `(?<full>\n    (?: [A-Za-z]: )? (?: [\\/][^\\/:*?""<>\|\s]+ )+       # drive-rooted or UNC-like\n  \|     [^\\/:*?""<>\|\s]+ (?: [\\/][^\\/:*?""<>\|\s]+ )+  # relati` … | `dotnet_nested_repeat_unicode_000` | `fe2139fd01086408` | Open |
| 2347 | 1.30× | 630,888 | 483,650 | `alternating` | `.* \| .* \| .*` | `go_alternation_unicode_002` | `b667ad2c419dd759` | Open |
| 2348 | 1.30× | 12,504 | 9,588 | `literal_dense` | `(?<full>\n    (?: [A-Za-z]: )? (?: [\\/][^\\/:*?""<>\|\s]+ )+       # drive-rooted or UNC-like\n  \|     [^\\/:*?""<>\|\s]+ (?: [\\/][^\\/:*?""<>\|\s]+ )+  # relati` … | `dotnet_nested_repeat_unicode_000` | `fe2139fd01086408` | Open |
| 2349 | 1.30× | 12,504 | 9,588 | `zero_run` | `(?<full>\n    (?: [A-Za-z]: )? (?: [\\/][^\\/:*?""<>\|\s]+ )+       # drive-rooted or UNC-like\n  \|     [^\\/:*?""<>\|\s]+ (?: [\\/][^\\/:*?""<>\|\s]+ )+  # relati` … | `dotnet_nested_repeat_unicode_000` | `fe2139fd01086408` | Open |
| 2350 | 1.30× | 161,306 | 123,693 | `ascii_prose` | `(?i)\brate[_ -]?limit\b\|\b429\b\|too many requests` | `go_alternation_unicode_anchored_004` | `70423e5c9ec71c8c` | Open |
| 2351 | 1.30× | 688 | 528 | `pattern_text` | `\{(?<prefix>[- ._\[(]*)(?<token>(?:quality)(?:(?<separator>[- ._]+)(?:title))?)(?<suffix>[- ._)\]]*)\}` | `dotnet_nested_repeat_ascii_000` | `61e59d5180245a1a` | Open |
| 2352 | 1.30× | 6,488 | 4,980 | `a_run_4096` | `(?<full>\n    (?: [A-Za-z]: )? (?: [\\/][^\\/:*?""<>\|\s]+ )+       # drive-rooted or UNC-like\n  \|     [^\\/:*?""<>\|\s]+ (?: [\\/][^\\/:*?""<>\|\s]+ )+  # relati` … | `dotnet_nested_repeat_unicode_000` | `fe2139fd01086408` | Open |
| 2353 | 1.30× | 96,463 | 74,100 | `a_run_65536` | `(ttl\|hlim)=(\d+)` | `go_alternation_unicode_000` | `1dad0241bc6bd229` | Open |
| 2354 | 1.30× | 96,459 | 74,109 | `a_run_65536` | `[\(\[\{]REQ(UEST(ED)?)?[\)\]\}]` | `dotnet_nested_repeat_ascii_000` | `3e9da2787baf0bc0` | Open |
| 2355 | 1.30× | 610 | 469 | `pattern_text` | `\b(2160p), 4K\b` | `dotnet_capture_ascii_anchored_000` | `ee82472a08cc5b6a` | Open |
| 2356 | 1.30× | 28,712 | 22,093 | `ascii_prose` | `(?<full>\n    (?: [A-Za-z]: )? (?: [\\/][^\\/:*?""<>\|\s]+ )+       # drive-rooted or UNC-like\n  \|     [^\\/:*?""<>\|\s]+ (?: [\\/][^\\/:*?""<>\|\s]+ )+  # relati` … | `dotnet_nested_repeat_unicode_000` | `fe2139fd01086408` | Open |
| 2357 | 1.30× | 365 | 281 | `pattern_text` | `[\u0060\u00B4\u2018\u2019]` | `dotnet_class_unicode_000` | `24a515f55fc63aac` | Open |
| 2358 | 1.30× | 3,391 | 2,612 | `space_run` | `Invalid Solution Checker Rule Override` | `go_literal_ascii_001` | `ca0ee3906a41fcd6` | Open |
| 2359 | 1.30× | 26,955 | 20,769 | `a_run_65536` | `(?i)(?:git\+)?(?:https?\|ftps?\|ssh\|git\|s3\|gs)://` | `go_alternation_unicode_001` | `c63e2e956dd54b60` | Open |
| 2360 | 1.30× | 791,155 | 609,854 | `literal_dense` | `\bPart\s+\d+\b` | `dotnet_repeat_unicode_anchored_004` | `435cd555094c9bf3` | Open |
| 2361 | 1.30× | 4,650 | 3,585 | `literal_dense` | `` ['`´] `` | `go_class_unicode_001` | `d2bdfb8c821aadfa` | Open |
| 2362 | 1.30× | 581 | 448 | `a_run_256` | `(</head\s*>)` | `dotnet_repeat_unicode_000` | `a16670bcdf9f24ec` | Open |
| 2363 | 1.30× | 4,650 | 3,587 | `newline_run` | `` ['`´] `` | `go_class_unicode_001` | `d2bdfb8c821aadfa` | Open |
| 2364 | 1.30× | 4,650 | 3,587 | `zero_run` | `` ['`´] `` | `go_class_unicode_001` | `d2bdfb8c821aadfa` | Open |
| 2365 | 1.30× | 3,373 | 2,603 | `newline_run` | `environment_name must not be empty` | `go_literal_ascii_001` | `e20d3f13a8f02fb0` | Open |
| 2366 | 1.30× | 3,373 | 2,603 | `zero_run` | `environment_name must not be empty` | `go_literal_ascii_001` | `e20d3f13a8f02fb0` | Open |
| 2367 | 1.30× | 11,979 | 9,249 | `alternating` | `(?i)(?:git\+)?(?:https?\|ftps?\|ssh\|git\|s3\|gs)://` | `go_alternation_unicode_001` | `c63e2e956dd54b60` | Open |
| 2368 | 1.30× | 654 | 505 | `pattern_text` | `v(?<major>\d+)\.(?<minor>\d+)\.(?<build>\d+)` | `dotnet_repeat_unicode_003` | `cf40ddcb99421216` | Open |
| 2369 | 1.29× | 2,461 | 1,902 | `literal_sparse` | `(?:^\|, )` | `go_alternation_ascii_anchored_001` | `683cb6a9614e59bb` | Open |
| 2370 | 1.29× | 2,452 | 1,896 | `space_run` | `(?:^\|, )` | `go_alternation_ascii_anchored_001` | `683cb6a9614e59bb` | Open |
| 2371 | 1.29× | 556 | 430 | `pattern_text` | `^.*?\/\s*` | `dotnet_repeat_unicode_anchored_001` | `86703ca61ff36b48` | Open |
| 2372 | 1.29× | 4,650 | 3,598 | `literal_sparse` | `` ['`´] `` | `go_class_unicode_001` | `d2bdfb8c821aadfa` | Open |
| 2373 | 1.29× | 886 | 686 | `pattern_text` | `(\$\{[a-zA-Z_]\w*\}\|\$[a-zA-Z_]\w*)` | `go_alternation_unicode_000` | `801ac2c08cbcc15a` | Open |
| 2374 | 1.29× | 4,632 | 3,587 | `space_run` | `` ['`´] `` | `go_class_unicode_001` | `d2bdfb8c821aadfa` | Open |
| 2375 | 1.29× | 3,361 | 2,603 | `literal_dense` | `environment_name must not be empty` | `go_literal_ascii_001` | `e20d3f13a8f02fb0` | Open |
| 2376 | 1.29× | 515 | 399 | `pattern_text` | `spec\.spec\.devices\.requests\[(\d+)\]\.(deviceClassName\|selectors\|allocationMode\|count\|adminAccess\|tolerations\|derivedAttributes)` | `go_alternation_unicode_001` | `5032dd3381632c25` | Open |
| 2377 | 1.29× | 655,437 | 508,224 | `a_run_65536` | `^(\S+)\s+(\S.*)` | `dotnet_repeat_unicode_anchored_000` | `139371d16ad0d144` | Open |
| 2378 | 1.29× | 655,427 | 508,222 | `a_run_65536` | `(\w+\s\S+)` | `dotnet_repeat_unicode_000` | `7707bfcf58cbe02b` | Open |
| 2379 | 1.29× | 655,407 | 508,210 | `a_run_65536` | `(^\s+\|\s+$)` | `dotnet_alternation_unicode_anchored_000` | `39c6fa160be222da` | Open |
| 2380 | 1.29× | 655,407 | 508,210 | `a_run_65536` | `([\s-])Х+([\)\]])` | `dotnet_repeat_unicode_001` | `c1f535c6682a2c79` | Open |
| 2381 | 1.29× | 655,407 | 508,222 | `a_run_65536` | `([\s-])Х+([\s\)\]])` | `dotnet_repeat_unicode_001` | `c6d29849cd1e1e3c` | Open |
| 2382 | 1.29× | 655,407 | 508,222 | `a_run_65536` | `(?im)\s+(where\|group\s+by\|having\|order\|limit\|with)\s+?` | `go_alternation_unicode_000` | `3de74207e45bbd8a` | Open |
| 2383 | 1.29× | 655,412 | 508,226 | `a_run_65536` | `^(.*\s.*?)(\\*)$` | `dotnet_repeat_unicode_anchored_000` | `d36b0318c3209105` | Open |
| 2384 | 1.29× | 655,405 | 508,222 | `a_run_65536` | `(?im)\s+(full\s+outer\s+join\|left\s+outer\s+join\|right\s+outer\s+join\|full\s+join\|cross\s+join\|inner\s+join\|outer\s+join\|left\s+join\|right\s+join\|join)\s+?` | `go_alternation_unicode_000` | `b369c225a432204b` | Open |
| 2385 | 1.29× | 655,405 | 508,222 | `a_run_65536` | `(?is)\s+(?:LANGUAGE\|AS\|SET\|SECURITY\|STABLE\|IMMUTABLE\|VOLATILE\|STRICT\|PARALLEL\|COST\|ROWS\|WINDOW\|LEAKPROOF\|CALLED\|RETURNS)\b` | `go_alternation_unicode_anchored_003` | `a7b16cd7398b8379` | Open |
| 2386 | 1.29× | 655,389 | 508,222 | `a_run_65536` | `\p{Pd}` | `dotnet_class_unicode_000` | `1b5f3ab0bac3df55` | Open |
| 2387 | 1.29× | 2,452 | 1,902 | `literal_dense` | `(?:^\|, )` | `go_alternation_ascii_anchored_001` | `683cb6a9614e59bb` | Open |
| 2388 | 1.29× | 2,452 | 1,902 | `newline_run` | `(?:^\|, )` | `go_alternation_ascii_anchored_001` | `683cb6a9614e59bb` | Open |
| 2389 | 1.29× | 2,452 | 1,902 | `zero_run` | `(?:^\|, )` | `go_alternation_ascii_anchored_001` | `683cb6a9614e59bb` | Open |
| 2390 | 1.29× | 428 | 332 | `pattern_text` | `\(\d{4}\)$` | `dotnet_repeat_unicode_anchored_005` | `573b5cba01912312` | Open |
| 2391 | 1.29× | 82,229 | 63,806 | `literal_dense` | `(?i)(?:^\|\s)MAXVALUE\s+(-?\d+)` | `go_alternation_unicode_anchored_003` | `c09b41d260789b3e` | Open |
| 2392 | 1.29× | 82,229 | 63,806 | `literal_dense` | `(?i)(?:^\|\s)MINVALUE\s+(-?\d+)` | `go_alternation_unicode_anchored_003` | `5eb3ad6697009b00` | Open |
| 2393 | 1.29× | 3,366 | 2,612 | `literal_dense` | `LaTeX Warning: There were undefined references` | `go_literal_ascii_000` | `98863f44f474fa40` | Open |
| 2394 | 1.29× | 192,029 | 149,118 | `ascii_prose` | `\p{Pd}` | `dotnet_class_unicode_000` | `1b5f3ab0bac3df55` | Open |
| 2395 | 1.29× | 56,118 | 43,624 | `alternating` | `(?i)(sk-[a-zA-Z0-9]{8,}\|sk_live_[a-zA-Z0-9]+\|Bearer\s+[a-zA-Z0-9._\-]+\|(?:key\|token)=[a-zA-Z0-9._\-]+)` | `go_alternation_unicode_000` | `bae33f2877b4e2f1` | Open |
| 2396 | 1.29× | 81,997 | 63,808 | `zero_run` | `^(\S+)\s+(\S.*)` | `dotnet_repeat_unicode_anchored_000` | `139371d16ad0d144` | Open |
| 2397 | 1.28× | 82,017 | 63,832 | `literal_sparse` | `(^\s+\|\s+$)` | `dotnet_alternation_unicode_anchored_000` | `39c6fa160be222da` | Open |
| 2398 | 1.28× | 82,017 | 63,832 | `literal_sparse` | `([\s-])Х+([\)\]])` | `dotnet_repeat_unicode_001` | `c1f535c6682a2c79` | Open |
| 2399 | 1.28× | 81,983 | 63,806 | `newline_run` | `(?:^\|[^A-Za-z0-9+/])(?:[A-Za-z0-9+/]{40,}={0,2})(?:$\|[^A-Za-z0-9+/=])` | `go_alternation_unicode_anchored_003` | `bb1537ecc0e0ba3b` | Open |
| 2400 | 1.28× | 81,983 | 63,806 | `space_run` | `(?:^\|[^A-Za-z0-9+/])(?:[A-Za-z0-9+/]{40,}={0,2})(?:$\|[^A-Za-z0-9+/=])` | `go_alternation_unicode_anchored_003` | `bb1537ecc0e0ba3b` | Open |
| 2401 | 1.28× | 81,967 | 63,794 | `zero_run` | `(^\s+\|\s+$)` | `dotnet_alternation_unicode_anchored_000` | `39c6fa160be222da` | Open |
| 2402 | 1.28× | 81,967 | 63,794 | `zero_run` | `([\s-])Х+([\)\]])` | `dotnet_repeat_unicode_001` | `c1f535c6682a2c79` | Open |
| 2403 | 1.28× | 81,982 | 63,806 | `zero_run` | `(\w+\s\S+)` | `dotnet_repeat_unicode_000` | `7707bfcf58cbe02b` | Open |
| 2404 | 1.28× | 848 | 660 | `a_run_256` | `(?<full>\n    (?: [A-Za-z]: )? (?: [\\/][^\\/:*?""<>\|\s]+ )+       # drive-rooted or UNC-like\n  \|     [^\\/:*?""<>\|\s]+ (?: [\\/][^\\/:*?""<>\|\s]+ )+  # relati` … | `dotnet_nested_repeat_unicode_000` | `fe2139fd01086408` | Open |
| 2405 | 1.28× | 82,047 | 63,858 | `literal_sparse` | `^(\S+)\s+(\S.*)` | `dotnet_repeat_unicode_anchored_000` | `139371d16ad0d144` | Open |
| 2406 | 1.28× | 82,037 | 63,856 | `literal_sparse` | `(\w+\s\S+)` | `dotnet_repeat_unicode_000` | `7707bfcf58cbe02b` | Open |
| 2407 | 1.28× | 81,947 | 63,786 | `literal_dense` | `(^\s+\|\s+$)` | `dotnet_alternation_unicode_anchored_000` | `39c6fa160be222da` | Open |
| 2408 | 1.28× | 81,947 | 63,786 | `literal_dense` | `([\s-])Х+([\)\]])` | `dotnet_repeat_unicode_001` | `c1f535c6682a2c79` | Open |
| 2409 | 1.28× | 3,344 | 2,603 | `space_run` | `environment_name must not be empty` | `go_literal_ascii_001` | `e20d3f13a8f02fb0` | Open |
| 2410 | 1.28× | 81,967 | 63,806 | `zero_run` | `([\s-])Х+([\s\)\]])` | `dotnet_repeat_unicode_001` | `c6d29849cd1e1e3c` | Open |
| 2411 | 1.28× | 81,967 | 63,806 | `zero_run` | `(?im)\s+(where\|group\s+by\|having\|order\|limit\|with)\s+?` | `go_alternation_unicode_000` | `3de74207e45bbd8a` | Open |
| 2412 | 1.28× | 81,972 | 63,810 | `zero_run` | `^(.*\s.*?)(\\*)$` | `dotnet_repeat_unicode_anchored_000` | `d36b0318c3209105` | Open |
| 2413 | 1.28× | 81,965 | 63,806 | `zero_run` | `(?im)\s+(full\s+outer\s+join\|left\s+outer\s+join\|right\s+outer\s+join\|full\s+join\|cross\s+join\|inner\s+join\|outer\s+join\|left\s+join\|right\s+join\|join)\s+?` | `go_alternation_unicode_000` | `b369c225a432204b` | Open |
| 2414 | 1.28× | 81,965 | 63,806 | `zero_run` | `(?is)\s+(?:LANGUAGE\|AS\|SET\|SECURITY\|STABLE\|IMMUTABLE\|VOLATILE\|STRICT\|PARALLEL\|COST\|ROWS\|WINDOW\|LEAKPROOF\|CALLED\|RETURNS)\b` | `go_alternation_unicode_anchored_003` | `a7b16cd7398b8379` | Open |
| 2415 | 1.28× | 82,017 | 63,856 | `literal_sparse` | `([\s-])Х+([\s\)\]])` | `dotnet_repeat_unicode_001` | `c6d29849cd1e1e3c` | Open |
| 2416 | 1.28× | 82,022 | 63,860 | `literal_sparse` | `^(.*\s.*?)(\\*)$` | `dotnet_repeat_unicode_anchored_000` | `d36b0318c3209105` | Open |
| 2417 | 1.28× | 82,055 | 63,887 | `literal_sparse` | `(?is)\s+(?:LANGUAGE\|AS\|SET\|SECURITY\|STABLE\|IMMUTABLE\|VOLATILE\|STRICT\|PARALLEL\|COST\|ROWS\|WINDOW\|LEAKPROOF\|CALLED\|RETURNS)\b` | `go_alternation_unicode_anchored_003` | `a7b16cd7398b8379` | Open |
| 2418 | 1.28× | 82,015 | 63,856 | `literal_sparse` | `(?im)\s+(full\s+outer\s+join\|left\s+outer\s+join\|right\s+outer\s+join\|full\s+join\|cross\s+join\|inner\s+join\|outer\s+join\|left\s+join\|right\s+join\|join)\s+?` | `go_alternation_unicode_000` | `b369c225a432204b` | Open |
| 2419 | 1.28× | 81,949 | 63,806 | `literal_dense` | `\p{Pd}` | `dotnet_class_unicode_000` | `1b5f3ab0bac3df55` | Open |
| 2420 | 1.28× | 81,949 | 63,806 | `newline_run` | `\p{Pd}` | `dotnet_class_unicode_000` | `1b5f3ab0bac3df55` | Open |
| 2421 | 1.28× | 81,949 | 63,806 | `space_run` | `\p{Pd}` | `dotnet_class_unicode_000` | `1b5f3ab0bac3df55` | Open |
| 2422 | 1.28× | 81,949 | 63,806 | `zero_run` | `\p{Pd}` | `dotnet_class_unicode_000` | `1b5f3ab0bac3df55` | Open |
| 2423 | 1.28× | 81,977 | 63,828 | `literal_dense` | `^(\S+)\s+(\S.*)` | `dotnet_repeat_unicode_anchored_000` | `139371d16ad0d144` | Open |
| 2424 | 1.28× | 3,659 | 2,849 | `newline_run` | `(?i)(?:git\+)?(?:https?\|ftps?\|ssh\|git\|s3\|gs)://` | `go_alternation_unicode_001` | `c63e2e956dd54b60` | Open |
| 2425 | 1.28× | 3,659 | 2,849 | `space_run` | `(?i)(?:git\+)?(?:https?\|ftps?\|ssh\|git\|s3\|gs)://` | `go_alternation_unicode_001` | `c63e2e956dd54b60` | Open |
| 2426 | 1.28× | 3,659 | 2,849 | `zero_run` | `(?i)(?:git\+)?(?:https?\|ftps?\|ssh\|git\|s3\|gs)://` | `go_alternation_unicode_001` | `c63e2e956dd54b60` | Open |
| 2427 | 1.28× | 81,967 | 63,826 | `literal_dense` | `(\w+\s\S+)` | `dotnet_repeat_unicode_000` | `7707bfcf58cbe02b` | Open |
| 2428 | 1.28× | 565 | 440 | `pattern_text` | `(?:\/virtualMachines\/)([^\/]+){1}` | `dotnet_repeat_unicode_002` | `662a529973d9faf6` | Open |
| 2429 | 1.28× | 82,027 | 63,888 | `literal_sparse` | `(?im)\s+(where\|group\s+by\|having\|order\|limit\|with)\s+?` | `go_alternation_unicode_000` | `3de74207e45bbd8a` | Open |
| 2430 | 1.28× | 81,947 | 63,826 | `literal_dense` | `([\s-])Х+([\s\)\]])` | `dotnet_repeat_unicode_001` | `c6d29849cd1e1e3c` | Open |
| 2431 | 1.28× | 81,947 | 63,826 | `literal_dense` | `(?im)\s+(where\|group\s+by\|having\|order\|limit\|with)\s+?` | `go_alternation_unicode_000` | `3de74207e45bbd8a` | Open |
| 2432 | 1.28× | 81,952 | 63,830 | `literal_dense` | `^(.*\s.*?)(\\*)$` | `dotnet_repeat_unicode_anchored_000` | `d36b0318c3209105` | Open |
| 2433 | 1.28× | 81,945 | 63,826 | `literal_dense` | `(?im)\s+(full\s+outer\s+join\|left\s+outer\s+join\|right\s+outer\s+join\|full\s+join\|cross\s+join\|inner\s+join\|outer\s+join\|left\s+join\|right\s+join\|join)\s+?` | `go_alternation_unicode_000` | `b369c225a432204b` | Open |
| 2434 | 1.28× | 81,945 | 63,826 | `literal_dense` | `(?is)\s+(?:LANGUAGE\|AS\|SET\|SECURITY\|STABLE\|IMMUTABLE\|VOLATILE\|STRICT\|PARALLEL\|COST\|ROWS\|WINDOW\|LEAKPROOF\|CALLED\|RETURNS)\b` | `go_alternation_unicode_anchored_003` | `a7b16cd7398b8379` | Open |
| 2435 | 1.28× | 81,969 | 63,857 | `literal_sparse` | `\p{Pd}` | `dotnet_class_unicode_000` | `1b5f3ab0bac3df55` | Open |
| 2436 | 1.28× | 2,954 | 2,304 | `a_run_256` | `^(?<title>.+?)(?:\W\|_.)?[\(\[]?(?<year>\d{4})[\]\)]?` | `dotnet_alternation_unicode_anchored_000` | `586f14af93a01bec` | Open |
| 2437 | 1.28× | 606 | 473 | `pattern_text` | `(?:(\w+)="([^"]*)")+` | `dotnet_nested_repeat_unicode_001` | `ef43159595faa6b1` | Open |
| 2438 | 1.28× | 495,592 | 386,944 | `ascii_prose` | `(([=><%!])+\|)( \|)((\d\|_)+)` | `go_alternation_unicode_000` | `123192f4293be808` | Open |
| 2439 | 1.28× | 2,947 | 2,302 | `a_run_256` | `(.+)\b\d{4}(\.\d{2}\.\d{2})?\b` | `dotnet_nested_repeat_unicode_anchored_000` | `26ff791837ea00a9` | Open |
| 2440 | 1.28× | 41,037 | 32,064 | `a_run_4096` | `^(\S+)\s+(\S.*)` | `dotnet_repeat_unicode_anchored_000` | `139371d16ad0d144` | Open |
| 2441 | 1.28× | 41,027 | 32,062 | `a_run_4096` | `(\w+\s\S+)` | `dotnet_repeat_unicode_000` | `7707bfcf58cbe02b` | Open |
| 2442 | 1.28× | 41,007 | 32,050 | `a_run_4096` | `(^\s+\|\s+$)` | `dotnet_alternation_unicode_anchored_000` | `39c6fa160be222da` | Open |
| 2443 | 1.28× | 41,007 | 32,050 | `a_run_4096` | `([\s-])Х+([\)\]])` | `dotnet_repeat_unicode_001` | `c1f535c6682a2c79` | Open |
| 2444 | 1.28× | 41,007 | 32,062 | `a_run_4096` | `([\s-])Х+([\s\)\]])` | `dotnet_repeat_unicode_001` | `c6d29849cd1e1e3c` | Open |
| 2445 | 1.28× | 41,007 | 32,062 | `a_run_4096` | `(?im)\s+(where\|group\s+by\|having\|order\|limit\|with)\s+?` | `go_alternation_unicode_000` | `3de74207e45bbd8a` | Open |
| 2446 | 1.28× | 41,012 | 32,066 | `a_run_4096` | `^(.*\s.*?)(\\*)$` | `dotnet_repeat_unicode_anchored_000` | `d36b0318c3209105` | Open |
| 2447 | 1.28× | 41,005 | 32,062 | `a_run_4096` | `(?im)\s+(full\s+outer\s+join\|left\s+outer\s+join\|right\s+outer\s+join\|full\s+join\|cross\s+join\|inner\s+join\|outer\s+join\|left\s+join\|right\s+join\|join)\s+?` | `go_alternation_unicode_000` | `b369c225a432204b` | Open |
| 2448 | 1.28× | 41,005 | 32,062 | `a_run_4096` | `(?is)\s+(?:LANGUAGE\|AS\|SET\|SECURITY\|STABLE\|IMMUTABLE\|VOLATILE\|STRICT\|PARALLEL\|COST\|ROWS\|WINDOW\|LEAKPROOF\|CALLED\|RETURNS)\b` | `go_alternation_unicode_anchored_003` | `a7b16cd7398b8379` | Open |
| 2449 | 1.28× | 40,989 | 32,062 | `a_run_4096` | `\p{Pd}` | `dotnet_class_unicode_000` | `1b5f3ab0bac3df55` | Open |
| 2450 | 1.28× | 1,506 | 1,179 | `pattern_text` | `(?:\d?x?M?DVD-?[R59])(?:[ ._]\|$)` | `dotnet_alternation_unicode_anchored_001` | `a495b58fe529c730` | Open |
| 2451 | 1.28× | 615 | 482 | `a_run_256` | `Microsoft Visual Studio Solution File, Format Version (\d?\d.\d\d)` | `dotnet_repeat_unicode_002` | `5293d1378c4ecf57` | Open |
| 2452 | 1.28× | 37,699 | 29,548 | `unicode_prose` | `(?i)(?:please\s+wait\|try\s+again\s+in\|retry\s+after)\s+(\d+)\s*(?:seconds?\|secs?\|s)\b` | `go_alternation_unicode_anchored_003` | `d99ab5d40de9281e` | Open |
| 2453 | 1.28× | 37,698 | 29,548 | `unicode_prose` | `(?i)\b(monday\|tuesday\|wednesday\|thursday\|friday\|saturday\|sunday)\s+at\s+` | `dotnet_alternation_unicode_anchored_001` | `e8448155634a5931` | Open |
| 2454 | 1.28× | 176 | 138 | `pattern_text` | `\b[A-Za-z0-9]{32,128}\b` | `dotnet_repeat_ascii_anchored_001` | `9e3dcd0e02bbdc7f` | Open |
| 2455 | 1.27× | 12,263 | 9,624 | `literal_sparse` | `(?<full>\n    (?: [A-Za-z]: )? (?: [\\/][^\\/:*?""<>\|\s]+ )+       # drive-rooted or UNC-like\n  \|     [^\\/:*?""<>\|\s]+ (?: [\\/][^\\/:*?""<>\|\s]+ )+  # relati` … | `dotnet_nested_repeat_unicode_000` | `fe2139fd01086408` | Open |
| 2456 | 1.27× | 3,326 | 2,612 | `literal_dense` | `Invalid Solution Checker Rule Override` | `go_literal_ascii_001` | `ca0ee3906a41fcd6` | Open |
| 2457 | 1.27× | 12,355 | 9,705 | `literal_sparse` | `(ttl\|hlim)=(\d+)` | `go_alternation_unicode_000` | `1dad0241bc6bd229` | Open |
| 2458 | 1.27× | 3,460 | 2,720 | `literal_sparse` | `environment_name must not be empty` | `go_literal_ascii_001` | `e20d3f13a8f02fb0` | Open |
| 2459 | 1.27× | 1,995 | 1,569 | `a_run_4096` | `(?i)(?:git\+)?(?:https?\|ftps?\|ssh\|git\|s3\|gs)://` | `go_alternation_unicode_001` | `c63e2e956dd54b60` | Open |
| 2460 | 1.27× | 825 | 649 | `pattern_text` | `(,?)\s*\\+"[^\\+"]*\\+":null,?\|,(})` | `dotnet_alternation_unicode_001` | `f43699a2d67e1789` | Open |
| 2461 | 1.27× | 558 | 439 | `a_run_256` | `time=\s*(\d+:\d+:\d+\.\d+)\s*bitrate=` | `dotnet_repeat_unicode_005` | `ca493d0f29b3c910` | Open |
| 2462 | 1.26× | 12,185 | 9,633 | `literal_sparse` | `[\(\[\{]REQ(UEST(ED)?)?[\)\]\}]` | `dotnet_nested_repeat_ascii_000` | `3e9da2787baf0bc0` | Open |
| 2463 | 1.26× | 4,533 | 3,585 | `literal_dense` | `[\\/:*?<>]` | `go_class_ascii_000` | `ebe3242ffe3ab529` | Open |
| 2464 | 1.26× | 7,888 | 6,248 | `ascii_prose` | `0\.200 0\.200 0\.200 rg` | `go_literal_ascii_000` | `87e2e78e0bc241e0` | Open |
| 2465 | 1.26× | 685 | 543 | `pattern_text` | ` \d+(\.\d +) +  ` | `dotnet_repeat_unicode_001` | `f4f2f203dda143e3` | Open |
| 2466 | 1.26× | 33,849 | 26,883 | `a_run_65536` | `[\\/:*?<>]` | `go_class_ascii_000` | `ebe3242ffe3ab529` | Open |
| 2467 | 1.25× | 1,177 | 938 | `pattern_text` | `rancherKubernetesEngineConfig.privateRegistries[[0-9]+].password` | `go_class_unicode_000` | `c6f40ff8865e8a36` | Open |
| 2468 | 1.25× | 173 | 138 | `pattern_text` | `/fetch/[a-z0-9]{32}/(?<secret>[a-z0-9]{32})` | `dotnet_repeat_ascii_000` | `9df6fd16d67bd974` | Open |
| 2469 | 1.25× | 3,476 | 2,774 | `a_run_256` | `\<[^\[\]]*\>$` | `dotnet_repeat_unicode_anchored_003` | `d5efe34187ba4d05` | Open |
| 2470 | 1.25× | 638 | 510 | `pattern_text` | `\{[-{ ._\[(]*Release[- ._]Year[-} ._)\]]*\}` | `dotnet_repeat_ascii_000` | `efb6d5a1718a75e4` | Open |
| 2471 | 1.25× | 2,879 | 2,302 | `a_run_256` | `\d+(\.*\d+)+` | `dotnet_nested_repeat_unicode_000` | `9320bebec733d35b` | Open |
| 2472 | 1.25× | 2,877 | 2,302 | `a_run_256` | `(\d+)(?:[-–—](\d+))?` | `dotnet_nested_repeat_unicode_000` | `4da12a10275daad6` | Open |
| 2473 | 1.25× | 3,341 | 2,676 | `literal_sparse` | `(--username\|--password) [^ ]*` | `go_alternation_unicode_000` | `23f9efdbbb7feef7` | Open |
| 2474 | 1.25× | 923 | 740 | `pattern_text` | `OPENSSLDIR:\s*"([^"]+)"` | `dotnet_repeat_unicode_005` | `d42b199c6873e7f9` | Open |
| 2475 | 1.25× | 14,841 | 11,907 | `alternating` | `[\\/:*?<>]` | `go_class_ascii_000` | `ebe3242ffe3ab529` | Open |
| 2476 | 1.25× | 172 | 138 | `empty` | `\bLT(\d{9}\|\d{12})\b` | `go_alternation_unicode_anchored_002` | `a380fa12ef962366` | Open |
| 2477 | 1.24× | 7,916 | 6,368 | `ascii_prose` | `torrents\.php\?id=([0-9]+)` | `dotnet_repeat_ascii_000` | `d78f03e70ebd1ad7` | Open |
| 2478 | 1.24× | 2,860 | 2,302 | `a_run_256` | `(\d+)\s*(pi\|e)` | `dotnet_alternation_unicode_000` | `03cf6aa9b968cf2f` | Open |
| 2479 | 1.24× | 2,860 | 2,302 | `a_run_256` | `\d+[\.:/]\d+` | `dotnet_repeat_unicode_001` | `497f7e4418b26022` | Open |
| 2480 | 1.24× | 2,860 | 2,302 | `a_run_256` | `(?i)(?:^\|[^\w:.])(\d+[ \t]+(?:failed\|failures?\|errors?\|warnings?\|problems?))\b` | `go_alternation_unicode_anchored_003` | `f1361f988f22f0c0` | Open |
| 2481 | 1.24× | 2,860 | 2,302 | `a_run_256` | `\d.\d.\d` | `go_class_unicode_000` | `159699df8dc05d55` | Open |
| 2482 | 1.24× | 2,857 | 2,302 | `a_run_256` | `\b\d{4}[-\s]?\d{4}[-\s]?\d{4}[-\s]?\d{4}\b` | `dotnet_repeat_unicode_anchored_003` | `f2c0371ddd5cbc30` | Open |
| 2483 | 1.24× | 7,998 | 6,448 | `unicode_prose` | `torrents\.php\?id=([0-9]+)` | `dotnet_repeat_ascii_000` | `d78f03e70ebd1ad7` | Open |
| 2484 | 1.24× | 8,066 | 6,508 | `a_run_4096` | `(?i)token\|key\|secret\|password\|cookie\|auth` | `go_alternation_unicode_002` | `6572e78909d740c1` | Open |
| 2485 | 1.24× | 411 | 332 | `pattern_text` | `\bS(\d{2,4})$` | `dotnet_repeat_unicode_anchored_004` | `95c175eaeae61b69` | Open |
| 2486 | 1.24× | 554 | 448 | `a_run_256` | `cache[ ]*["]([^"]*)["]` | `dotnet_repeat_unicode_006` | `5699c1726b9ed124` | Open |
| 2487 | 1.24× | 10,089 | 8,163 | `unicode_prose` | `[\\/:*?<>]` | `go_class_ascii_000` | `ebe3242ffe3ab529` | Open |
| 2488 | 1.24× | 908 | 735 | `pattern_text` | `\s*([^'])\{[^{}]*\}` | `dotnet_repeat_unicode_001` | `fc8fe0c088d3666a` | Open |
| 2489 | 1.23× | 268,840 | 217,771 | `ascii_prose` | `[^ -:<-~\p{L}]` | `go_class_unicode_002` | `f4d0bc8405dd559b` | Open |
| 2490 | 1.23× | 595 | 482 | `a_run_256` | `(/providers/Microsoft\.Management/managementGroups/[^?/]+)\?api-version` | `dotnet_repeat_unicode_000` | `5346d2ad0af4d3df` | Open |
| 2491 | 1.23× | 1,298 | 1,054 | `pattern_text` | `(?i)"(password\|passwd\|pwd\|secret\|token\|api_key\|apikey\|access_token\|client_secret\|auth_token\|private_key)"\s*:\s*"[^"]*"` | `go_alternation_unicode_001` | `9f5fda9179bfdee2` | Open |
| 2492 | 1.23× | 527,608 | 428,909 | `ascii_prose` | `(.+?)\s*=\s*(.*)` | `dotnet_repeat_unicode_000` | `075492b5d8c99b9a` | Open |
| 2493 | 1.23× | 182,532 | 148,590 | `literal_sparse` | `^(?i)false\|true\|on$` | `go_alternation_unicode_anchored_004` | `995a37ce1d9f7bc4` | Open |
| 2494 | 1.22× | 655 | 536 | `pattern_text` | `(?:@\|v-on:)[\w-]+\s*=\s*"(\w+)` | `go_alternation_unicode_001` | `461b4a431f7e7c52` | Open |
| 2495 | 1.22× | 810 | 663 | `pattern_text` | `(?:Episodes?)+\s*[:]*\s+(\d+(?:-\d+)?)\s*of\s*([\w?])` | `dotnet_nested_repeat_unicode_000` | `c4aed21f813382a5` | Open |
| 2496 | 1.22× | 1,554 | 1,272 | `pattern_text` | `class="([^"]*)"\|class='([^']*)'` | `go_alternation_unicode_002` | `66fce3ca076a7b90` | Open |
| 2497 | 1.22× | 723 | 592 | `a_run_256` | `\b(((?:19[0-9]\|20[0-9])[0-9]))\b` | `go_alternation_ascii_anchored_000` | `1477c669d73cf4e5` | Open |
| 2498 | 1.22× | 32,953 | 26,992 | `a_run_65536` | `(\&\|\:\|\\\|\/)+` | `dotnet_repeat_ascii_000` | `024d4e046224fd44` | Open |
| 2499 | 1.22× | 15,459 | 12,676 | `literal_sparse` | `(?i)(pass(word\|phrase\|code)?\|pin)` | `go_alternation_unicode_000` | `c1ec70e12bcb845b` | Open |
| 2500 | 1.22× | 353,324 | 290,107 | `unicode_prose` | `[^\p{L}\p{N}\s]` | `dotnet_class_unicode_000` | `69c9a674fe03ba1e` | Open |
| 2501 | 1.22× | 168 | 138 | `empty` | `[\u0060\u00B4\u2018\u2019]` | `dotnet_class_unicode_000` | `24a515f55fc63aac` | Open |
| 2502 | 1.22× | 354,344 | 291,178 | `unicode_prose` | `[^ -:<-~\p{L}]` | `go_class_unicode_002` | `f4d0bc8405dd559b` | Open |
| 2503 | 1.22× | 455 | 374 | `a_run_256` | `<(movie\|tvshow\|episodedetails\|artist\|album\|musicvideo)>` | `dotnet_alternation_ascii_000` | `57a65cba0420ce7a` | Open |
| 2504 | 1.22× | 546 | 449 | `pattern_text` | `^(.+?)/(.+)$` | `dotnet_repeat_unicode_anchored_000` | `eedcad96777969e5` | Open |
| 2505 | 1.21× | 685 | 564 | `pattern_text` | `.+'(.+)'.+'(.+)'.+` | `dotnet_repeat_unicode_001` | `fd83bea9862a807a` | Open |
| 2506 | 1.21× | 655,433 | 541,097 | `a_run_65536` | `(?i:\s+as\s+\|\s+)([\w\-_\.]+)$` | `go_alternation_unicode_anchored_003` | `8391124251e8d1c3` | Open |
| 2507 | 1.21× | 799 | 660 | `a_run_256` | `\b(?:(?<q480p>480p\|640x480\|848x480)\|(?<q576p>576p)\|(?<q720p>720p\|1280x720)\|(?<q1080p>1080p\|1920x1080))\b` | `dotnet_alternation_ascii_anchored_000` | `98c1e5fcf9d4c030` | Open |
| 2508 | 1.21× | 822 | 679 | `pattern_text` | `\b\d{4}[-\s]?\d{4}[-\s]?\d{4}[-\s]?\d{4}\b` | `dotnet_repeat_unicode_anchored_003` | `f2c0371ddd5cbc30` | Open |
| 2509 | 1.21× | 1,192 | 985 | `pattern_text` | `\(([A-Za-z0-9()., -]+) \w+-\w+(?:\| android\| default)\) ([\w@.-]+)` | `go_alternation_unicode_001` | `a259f649df31d683` | Open |
| 2510 | 1.21× | 9,343 | 7,723 | `literal_sparse` | `(?i)\brate[_ -]?limit\b\|\b429\b\|too many requests` | `go_alternation_unicode_anchored_004` | `70423e5c9ec71c8c` | Open |
| 2511 | 1.21× | 14,521 | 12,016 | `alternating` | `(\&\|\:\|\\\|\/)+` | `dotnet_repeat_ascii_000` | `024d4e046224fd44` | Open |
| 2512 | 1.21× | 4,345 | 3,598 | `literal_sparse` | `[\\/:*?<>]` | `go_class_ascii_000` | `ebe3242ffe3ab529` | Open |
| 2513 | 1.21× | 3,388 | 2,808 | `literal_sparse` | `uid must be a non-empty string` | `go_literal_ascii_000` | `52ef24a1f379704c` | Open |
| 2514 | 1.21× | 3,388 | 2,808 | `newline_run` | `uid must be a non-empty string` | `go_literal_ascii_000` | `52ef24a1f379704c` | Open |
| 2515 | 1.21× | 3,388 | 2,808 | `zero_run` | `uid must be a non-empty string` | `go_literal_ascii_000` | `52ef24a1f379704c` | Open |
| 2516 | 1.21× | 82,013 | 67,978 | `literal_sparse` | `(?i:\s+as\s+\|\s+)([\w\-_\.]+)$` | `go_alternation_unicode_anchored_003` | `8391124251e8d1c3` | Open |
| 2517 | 1.21× | 81,993 | 68,009 | `literal_dense` | `(?i:\s+as\s+\|\s+)([\w\-_\.]+)$` | `go_alternation_unicode_anchored_003` | `8391124251e8d1c3` | Open |
| 2518 | 1.21× | 81,993 | 68,009 | `zero_run` | `(?i:\s+as\s+\|\s+)([\w\-_\.]+)$` | `go_alternation_unicode_anchored_003` | `8391124251e8d1c3` | Open |
| 2519 | 1.21× | 3,149 | 2,612 | `literal_sparse` | `VALIDATION_ACTION_INSPECT_NOT_ALLOWED` | `go_literal_ascii_000` | `b0bd91d2869dbae3` | Open |
| 2520 | 1.20× | 547 | 454 | `pattern_text` | `^(.*)%%(.*)%%` | `dotnet_repeat_unicode_anchored_000` | `34a79378b77cb085` | Open |
| 2521 | 1.20× | 3,517 | 2,922 | `literal_dense` | `/\*!\s*bundlerFriendlyImports\s*\*/` | `dotnet_repeat_unicode_005` | `ccccfa7a524bc409` | Open |
| 2522 | 1.20× | 556,275 | 462,930 | `unicode_prose` | `(\([\p{IsCyrillic}\W]+\))\|(^[\p{IsCyrillic}\W\d]+\/ )\|([\p{IsCyrillic} \-]+,+)\|([\p{IsCyrillic}]+)` | `dotnet_alternation_unicode_anchored_001` | `1a2f5cbdcc293443` | Open |
| 2523 | 1.20× | 4,438 | 3,694 | `literal_dense` | `(\&\|\:\|\\\|\/)+` | `dotnet_repeat_ascii_000` | `024d4e046224fd44` | Open |
| 2524 | 1.20× | 888 | 740 | `pattern_text` | `([^\(\)<>@,;:\\"/\[\]\?=\{\}\s]+)=([^,;\\"\s]+)` | `dotnet_repeat_unicode_000` | `b8114e64841dda32` | Open |
| 2525 | 1.20× | 41,033 | 34,217 | `a_run_4096` | `(?i:\s+as\s+\|\s+)([\w\-_\.]+)$` | `go_alternation_unicode_anchored_003` | `8391124251e8d1c3` | Open |
| 2526 | 1.20× | 3,366 | 2,808 | `space_run` | `uid must be a non-empty string` | `go_literal_ascii_000` | `52ef24a1f379704c` | Open |
| 2527 | 1.20× | 1,111 | 927 | `pattern_text` | `(?:%7[B\|b]\|\{){2}([^}]+)(?:%7[D\|d]\|\}){2}["'\)\}]*` | `go_alternation_unicode_001` | `b44e9c09c6b65d35` | Open |
| 2528 | 1.20× | 435 | 363 | `a_run_256` | `[\r\n\t\u0085\u2028\u2029]` | `dotnet_class_unicode_000` | `974e694edb880b78` | Open |
| 2529 | 1.20× | 435 | 363 | `a_run_256` | `['.\u0060\u00B4\u2018\u2019]` | `dotnet_class_unicode_000` | `2591593a83f2e323` | Open |
| 2530 | 1.20× | 9,910 | 8,272 | `unicode_prose` | `(\&\|\:\|\\\|\/)+` | `dotnet_repeat_ascii_000` | `024d4e046224fd44` | Open |
| 2531 | 1.20× | 3,496 | 2,922 | `newline_run` | `/\*!\s*bundlerFriendlyImports\s*\*/` | `dotnet_repeat_unicode_005` | `ccccfa7a524bc409` | Open |
| 2532 | 1.20× | 3,496 | 2,922 | `space_run` | `/\*!\s*bundlerFriendlyImports\s*\*/` | `dotnet_repeat_unicode_005` | `ccccfa7a524bc409` | Open |
| 2533 | 1.20× | 3,496 | 2,922 | `zero_run` | `/\*!\s*bundlerFriendlyImports\s*\*/` | `dotnet_repeat_unicode_005` | `ccccfa7a524bc409` | Open |
| 2534 | 1.20× | 165 | 138 | `empty` | `(?i)token\|key\|secret\|password\|cookie\|auth` | `go_alternation_unicode_002` | `6572e78909d740c1` | Open |
| 2535 | 1.19× | 4,281 | 3,587 | `newline_run` | `[\\/:*?<>]` | `go_class_ascii_000` | `ebe3242ffe3ab529` | Open |
| 2536 | 1.19× | 4,281 | 3,587 | `space_run` | `[\\/:*?<>]` | `go_class_ascii_000` | `ebe3242ffe3ab529` | Open |
| 2537 | 1.19× | 4,281 | 3,587 | `zero_run` | `[\\/:*?<>]` | `go_class_ascii_000` | `ebe3242ffe3ab529` | Open |
| 2538 | 1.19× | 699 | 586 | `pattern_text` | `(.+)\s+(.+)\s+\((push\|fetch)\)` | `go_alternation_unicode_000` | `62353e86dd3bb421` | Open |
| 2539 | 1.19× | 4,563 | 3,832 | `a_run_4096` | `\b(((?:19[0-9]\|20[0-9])[0-9]))\b` | `go_alternation_ascii_anchored_000` | `1477c669d73cf4e5` | Open |
| 2540 | 1.19× | 164 | 138 | `empty` | `/\*!\s*bundlerFriendlyImports\s*\*/` | `dotnet_repeat_unicode_005` | `ccccfa7a524bc409` | Open |
| 2541 | 1.19× | 8,659 | 7,288 | `newline_run` | `\b(((?:19[0-9]\|20[0-9])[0-9]))\b` | `go_alternation_ascii_anchored_000` | `1477c669d73cf4e5` | Open |
| 2542 | 1.19× | 8,659 | 7,288 | `space_run` | `\b(((?:19[0-9]\|20[0-9])[0-9]))\b` | `go_alternation_ascii_anchored_000` | `1477c669d73cf4e5` | Open |
| 2543 | 1.19× | 956 | 805 | `a_run_256` | `^([a-zA-Z0-9]\|[a-zA-Z0-9_][a-zA-Z0-9-_]{0,61}[a-zA-Z0-9_])(\.([a-zA-Z0-9]\|[a-zA-Z0-9_][a-zA-Z0-9-_]{0,61}[a-zA-Z0-9]))*(\.){0,1}$` | `go_nested_repeat_ascii_anchored_000` | `3f10a0ece77fcd03` | Open |
| 2544 | 1.19× | 956 | 805 | `a_run_4096` | `^([a-zA-Z0-9]\|[a-zA-Z0-9_][a-zA-Z0-9-_]{0,61}[a-zA-Z0-9_])(\.([a-zA-Z0-9]\|[a-zA-Z0-9_][a-zA-Z0-9-_]{0,61}[a-zA-Z0-9]))*(\.){0,1}$` | `go_nested_repeat_ascii_anchored_000` | `3f10a0ece77fcd03` | Open |
| 2545 | 1.19× | 956 | 805 | `a_run_65536` | `^([a-zA-Z0-9]\|[a-zA-Z0-9_][a-zA-Z0-9-_]{0,61}[a-zA-Z0-9_])(\.([a-zA-Z0-9]\|[a-zA-Z0-9_][a-zA-Z0-9-_]{0,61}[a-zA-Z0-9]))*(\.){0,1}$` | `go_nested_repeat_ascii_anchored_000` | `3f10a0ece77fcd03` | Open |
| 2546 | 1.19× | 956 | 805 | `literal_dense` | `^([a-zA-Z0-9]\|[a-zA-Z0-9_][a-zA-Z0-9-_]{0,61}[a-zA-Z0-9_])(\.([a-zA-Z0-9]\|[a-zA-Z0-9_][a-zA-Z0-9-_]{0,61}[a-zA-Z0-9]))*(\.){0,1}$` | `go_nested_repeat_ascii_anchored_000` | `3f10a0ece77fcd03` | Open |
| 2547 | 1.19× | 956 | 805 | `literal_sparse` | `^([a-zA-Z0-9]\|[a-zA-Z0-9_][a-zA-Z0-9-_]{0,61}[a-zA-Z0-9_])(\.([a-zA-Z0-9]\|[a-zA-Z0-9_][a-zA-Z0-9-_]{0,61}[a-zA-Z0-9]))*(\.){0,1}$` | `go_nested_repeat_ascii_anchored_000` | `3f10a0ece77fcd03` | Open |
| 2548 | 1.19× | 956 | 805 | `zero_run` | `^([a-zA-Z0-9]\|[a-zA-Z0-9_][a-zA-Z0-9-_]{0,61}[a-zA-Z0-9_])(\.([a-zA-Z0-9]\|[a-zA-Z0-9_][a-zA-Z0-9-_]{0,61}[a-zA-Z0-9]))*(\.){0,1}$` | `go_nested_repeat_ascii_anchored_000` | `3f10a0ece77fcd03` | Open |
| 2549 | 1.19× | 19,937 | 16,792 | `unicode_prose` | `\b(((?:19[0-9]\|20[0-9])[0-9]))\b` | `go_alternation_ascii_anchored_000` | `1477c669d73cf4e5` | Open |
| 2550 | 1.19× | 66,003 | 55,672 | `a_run_65536` | `\b(((?:19[0-9]\|20[0-9])[0-9]))\b` | `go_alternation_ascii_anchored_000` | `1477c669d73cf4e5` | Open |
| 2551 | 1.19× | 475,850 | 401,534 | `ascii_prose` | `.* \| .* \| .*` | `go_alternation_unicode_002` | `b667ad2c419dd759` | Open |
| 2552 | 1.18× | 952 | 805 | `a_run_256` | `^([a-zA-Z0-9]([a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?\.)+[a-zA-Z]{2,63}$` | `go_nested_repeat_ascii_anchored_000` | `34200afd78202dd0` | Open |
| 2553 | 1.18× | 952 | 805 | `a_run_4096` | `^([a-zA-Z0-9]([a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?\.)+[a-zA-Z]{2,63}$` | `go_nested_repeat_ascii_anchored_000` | `34200afd78202dd0` | Open |
| 2554 | 1.18× | 952 | 805 | `a_run_65536` | `^([a-zA-Z0-9]([a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?\.)+[a-zA-Z]{2,63}$` | `go_nested_repeat_ascii_anchored_000` | `34200afd78202dd0` | Open |
| 2555 | 1.18× | 952 | 805 | `literal_sparse` | `^([a-zA-Z0-9]([a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?\.)+[a-zA-Z]{2,63}$` | `go_nested_repeat_ascii_anchored_000` | `34200afd78202dd0` | Open |
| 2556 | 1.18× | 163 | 138 | `empty` | `(?i)must be set\|missing required` | `go_alternation_unicode_000` | `02c2ed5fdc146ef9` | Open |
| 2557 | 1.18× | 176,047 | 149,118 | `ascii_prose` | `(?m)^\s*(?:tcp\|udp)\s+.*\s+` | `go_alternation_unicode_anchored_002` | `f9901b3cc56ee86d` | Open |
| 2558 | 1.18× | 471 | 399 | `pattern_text` | `spec\.devices\.requests\[(\d+)\]\.(deviceClassName\|selectors\|allocationMode\|count\|adminAccess\|tolerations\|derivedAttributes)` | `go_alternation_unicode_001` | `87c049630fd8dcbc` | Open |
| 2559 | 1.18× | 435 | 369 | `a_run_256` | `(?i)(?:git\+)?(?:https?\|ftps?\|ssh\|git\|s3\|gs)://` | `go_alternation_unicode_001` | `c63e2e956dd54b60` | Open |
| 2560 | 1.18× | 12,039 | 10,216 | `literal_sparse` | `\b(part\|special\|edition\|christmas)\b\s?` | `dotnet_alternation_unicode_anchored_001` | `521af9eb8b408b10` | Open |
| 2561 | 1.18× | 3,066 | 2,603 | `literal_dense` | `VALIDATION_ACTION_INSPECT_NOT_ALLOWED` | `go_literal_ascii_000` | `b0bd91d2869dbae3` | Open |
| 2562 | 1.18× | 3,062 | 2,603 | `newline_run` | `VALIDATION_ACTION_INSPECT_NOT_ALLOWED` | `go_literal_ascii_000` | `b0bd91d2869dbae3` | Open |
| 2563 | 1.18× | 3,062 | 2,603 | `zero_run` | `VALIDATION_ACTION_INSPECT_NOT_ALLOWED` | `go_literal_ascii_000` | `b0bd91d2869dbae3` | Open |
| 2564 | 1.17× | 754 | 642 | `pattern_text` | `(\{original[- ._](?:title\|filename)\})` | `dotnet_alternation_ascii_000` | `e646983ff571b2c8` | Open |
| 2565 | 1.17× | 3,056 | 2,603 | `space_run` | `VALIDATION_ACTION_INSPECT_NOT_ALLOWED` | `go_literal_ascii_000` | `b0bd91d2869dbae3` | Open |
| 2566 | 1.17× | 14,850 | 12,652 | `newline_run` | `(?i)token\|key\|secret\|password\|cookie\|auth` | `go_alternation_unicode_002` | `6572e78909d740c1` | Open |
| 2567 | 1.17× | 14,850 | 12,652 | `zero_run` | `(?i)token\|key\|secret\|password\|cookie\|auth` | `go_alternation_unicode_002` | `6572e78909d740c1` | Open |
| 2568 | 1.17× | 14,838 | 12,652 | `space_run` | `(?i)token\|key\|secret\|password\|cookie\|auth` | `go_alternation_unicode_002` | `6572e78909d740c1` | Open |
| 2569 | 1.17× | 1,390 | 1,186 | `literal_sparse` | `-\d+\.jpg($\|\?)` | `dotnet_alternation_unicode_anchored_001` | `ae73f3f1ffae2f6e` | Open |
| 2570 | 1.17× | 3,132 | 2,676 | `literal_sparse` | `\bno\s+(?:argument\|parameter\|param\|filter\|identifier\|id)\b[^.\n]*\bprovided\b` | `go_alternation_unicode_anchored_002` | `79a80971cfc654f8` | Open |
| 2571 | 1.17× | 4,336 | 3,707 | `literal_sparse` | `(\&\|\:\|\\\|\/)+` | `dotnet_repeat_ascii_000` | `024d4e046224fd44` | Open |
| 2572 | 1.17× | 524 | 448 | `a_run_256` | `Id="[^"]*"` | `dotnet_repeat_unicode_005` | `55a50d76e11710fb` | Open |
| 2573 | 1.17× | 565,647 | 483,820 | `alternating` | `([+-][0-9]+)\|(-?/[1-9][0-9]*)` | `go_alternation_ascii_000` | `2e26f1f7d57a3118` | Open |
| 2574 | 1.17× | 485 | 415 | `unicode_prose` | `^[\w\.-]+$` | `dotnet_repeat_unicode_anchored_001` | `2b6bdd8de3d13234` | Open |
| 2575 | 1.17× | 3,667 | 3,138 | `pattern_text` | `(?i)(#\s*Experimental\|All APIs in this package are experimental\|This API is EXPERIMENTAL\|is currently experimental)` | `go_alternation_unicode_000` | `42523a0a1544d670` | Open |
| 2576 | 1.17× | 1,047 | 897 | `pattern_text` | `.*SELECT\s+(?<exp>\S+.*)\s+INTO\s+\:new.(?<col>\S+)\s+FROM\s+DUAL.*` | `dotnet_repeat_unicode_002` | `fbdf192c415a9322` | Open |
| 2577 | 1.17× | 15,488 | 13,280 | `literal_sparse` | `(?i)(?:please\s+wait\|try\s+again\s+in\|retry\s+after)\s+(\d+)\s*(?:seconds?\|secs?\|s)\b` | `go_alternation_unicode_anchored_003` | `d99ab5d40de9281e` | Open |
| 2578 | 1.17× | 577 | 495 | `pattern_text` | `(?<field>\d):\s+(?<value>\d+)` | `dotnet_repeat_unicode_001` | `78c1b416ab6be47d` | Open |
| 2579 | 1.16× | 11,857 | 10,190 | `literal_sparse` | `(?i)\b((UNRATED))\b` | `go_class_ascii_anchored_000` | `05bdade111ad204b` | Open |
| 2580 | 1.16× | 686 | 590 | `pattern_text` | `ln\s*\(` | `dotnet_repeat_unicode_005` | `eca121e216f63138` | Open |
| 2581 | 1.16× | 1,226,543 | 1,055,372 | `ascii_prose` | `(\s\|^\|\(\|\[)` | `go_alternation_unicode_anchored_000` | `392ca2f93290d650` | Open |
| 2582 | 1.16× | 681 | 586 | `pattern_text` | `(?i)(?:^\|\s)MINVALUE\s+(-?\d+)` | `go_alternation_unicode_anchored_003` | `5eb3ad6697009b00` | Open |
| 2583 | 1.16× | 836 | 721 | `pattern_text` | `\&xl=(?<size>\d+)` | `dotnet_repeat_unicode_002` | `0f73a5fbee7e3fb2` | Open |
| 2584 | 1.16× | 8,445 | 7,287 | `literal_sparse` | `\b(((?:19[0-9]\|20[0-9])[0-9]))\b` | `go_alternation_ascii_anchored_000` | `1477c669d73cf4e5` | Open |
| 2585 | 1.16× | 4,281 | 3,696 | `newline_run` | `(\&\|\:\|\\\|\/)+` | `dotnet_repeat_ascii_000` | `024d4e046224fd44` | Open |
| 2586 | 1.16× | 4,281 | 3,696 | `space_run` | `(\&\|\:\|\\\|\/)+` | `dotnet_repeat_ascii_000` | `024d4e046224fd44` | Open |
| 2587 | 1.16× | 4,281 | 3,696 | `zero_run` | `(\&\|\:\|\\\|\/)+` | `dotnet_repeat_ascii_000` | `024d4e046224fd44` | Open |
| 2588 | 1.16× | 3,249 | 2,808 | `literal_dense` | `uid must be a non-empty string` | `go_literal_ascii_000` | `52ef24a1f379704c` | Open |
| 2589 | 1.16× | 73,790 | 63,806 | `newline_run` | `(([=><%!])+\|)( \|)((\d\|_)+)` | `go_alternation_unicode_000` | `123192f4293be808` | Open |
| 2590 | 1.16× | 73,790 | 63,806 | `space_run` | `(([=><%!])+\|)( \|)((\d\|_)+)` | `go_alternation_unicode_000` | `123192f4293be808` | Open |
| 2591 | 1.16× | 29,174 | 25,233 | `alternating` | `\b(((?:19[0-9]\|20[0-9])[0-9]))\b` | `go_alternation_ascii_anchored_000` | `1477c669d73cf4e5` | Open |
| 2592 | 1.16× | 249,629 | 215,924 | `ascii_prose` | `[\u0000-\u0008\u000A-\u001F\u0100-\uFFFF]` | `dotnet_class_unicode_000` | `b094722d3023f481` | Open |
| 2593 | 1.15× | 4,261 | 3,696 | `newline_run` | `(\:(owner\|repo\|branch)\b\|\{[a-z]+\})` | `go_alternation_ascii_anchored_000` | `dded5aeb9573ca1b` | Open |
| 2594 | 1.15× | 4,261 | 3,696 | `space_run` | `(\:(owner\|repo\|branch)\b\|\{[a-z]+\})` | `go_alternation_ascii_anchored_000` | `dded5aeb9573ca1b` | Open |
| 2595 | 1.15× | 4,261 | 3,696 | `zero_run` | `(\:(owner\|repo\|branch)\b\|\{[a-z]+\})` | `go_alternation_ascii_anchored_000` | `dded5aeb9573ca1b` | Open |
| 2596 | 1.15× | 981 | 851 | `pattern_text` | `(?i)\b((PROPER))\b` | `go_class_ascii_anchored_000` | `dd9d9c3aa8959a86` | Open |
| 2597 | 1.15× | 159 | 138 | `empty` | `(?:\/images\/)([^\/]+){1}` | `dotnet_repeat_unicode_002` | `567536f0b26f3383` | Open |
| 2598 | 1.15× | 159 | 138 | `empty` | `\[THOUGHT\](?<thought>.+)` | `dotnet_repeat_unicode_002` | `76727aaeb891c3da` | Open |
| 2599 | 1.15× | 159 | 138 | `empty` | `(?:\/virtualMachines\/)([^\/]+){1}` | `dotnet_repeat_unicode_002` | `662a529973d9faf6` | Open |
| 2600 | 1.15× | 781 | 679 | `pattern_text` | `Stream #\d+:\d+(?:\(.+?\))?: Video: (?<Codec>.+?) \(.+?,.+?, (?<Width>\d+)x(?<Height>\d+).+?, (?<FPS>\d+(?:\.\d+)?) fps` | `dotnet_nested_repeat_unicode_001` | `a295859295e3e961` | Open |
| 2601 | 1.15× | 623 | 542 | `pattern_text` | `^[\/\\\$\%]+$\|^.*[<>].*$` | `dotnet_alternation_unicode_anchored_001` | `e1477baf5c40b5dc` | Open |
| 2602 | 1.15× | 1,795 | 1,562 | `a_run_4096` | `(/providers/Microsoft\.Management/managementGroups/[^?/]+)\?api-version` | `dotnet_repeat_unicode_000` | `5346d2ad0af4d3df` | Open |
| 2603 | 1.15× | 3,532 | 3,081 | `pattern_text` | `(?i)(?:please\s+wait\|try\s+again\s+in\|retry\s+after)\s+(\d+)\s*(?:seconds?\|secs?\|s)\b` | `go_alternation_unicode_anchored_003` | `d99ab5d40de9281e` | Open |
| 2604 | 1.15× | 503 | 439 | `a_run_256` | `(xmlns:?[^=]*=["][^"]*["])` | `dotnet_repeat_unicode_000` | `31a4f054d7d0b267` | Open |
| 2605 | 1.14× | 115,192 | 100,637 | `ascii_prose` | `([+-][0-9]+)\|(-?/[1-9][0-9]*)` | `go_alternation_ascii_000` | `2e26f1f7d57a3118` | Open |
| 2606 | 1.14× | 2,637 | 2,304 | `a_run_256` | `^(\S+)\s+(\S.*)` | `dotnet_repeat_unicode_anchored_000` | `139371d16ad0d144` | Open |
| 2607 | 1.14× | 974,550 | 851,775 | `unicode_prose` | `^(?P<analogValue>-?[0-9.]+)\s(?P<analogUnit>.*)\|(?P<status>.+)\|^$` | `go_alternation_unicode_anchored_004` | `85d92b32cb05aa65` | Open |
| 2608 | 1.14× | 3,208 | 2,808 | `newline_run` | `Invalid Attribute Combination` | `go_literal_ascii_000` | `228cfbb90a42b1a7` | Open |
| 2609 | 1.14× | 3,208 | 2,808 | `zero_run` | `Invalid Attribute Combination` | `go_literal_ascii_000` | `228cfbb90a42b1a7` | Open |
| 2610 | 1.14× | 3,208 | 2,809 | `literal_sparse` | `Invalid Attribute Combination` | `go_literal_ascii_000` | `228cfbb90a42b1a7` | Open |
| 2611 | 1.14× | 4,602 | 4,031 | `pattern_text` | ` (?ix)\n      \[\n        (\n          (?:[A-F0-9]{1,4}:){7}[A-F0-9]{1,4}              \|\n          (?:[A-F0-9]{1,4}:){1,7}:                         \|\n          ` … | `dotnet_nested_repeat_unicode_001` | `30f6c3e9836f0135` | Open |
| 2612 | 1.14× | 3,205 | 2,808 | `literal_sparse` | `in an environment group` | `go_literal_ascii_001` | `f242c184b99d4623` | Open |
| 2613 | 1.14× | 2,627 | 2,302 | `a_run_256` | `(\w+\s\S+)` | `dotnet_repeat_unicode_000` | `7707bfcf58cbe02b` | Open |
| 2614 | 1.14× | 48,501 | 42,581 | `ascii_prose` | `(\.\d{7})\d+` | `dotnet_repeat_unicode_000` | `df38c9efab4d0bc2` | Open |
| 2615 | 1.14× | 2,607 | 2,290 | `a_run_256` | `(^\s+\|\s+$)` | `dotnet_alternation_unicode_anchored_000` | `39c6fa160be222da` | Open |
| 2616 | 1.14× | 2,607 | 2,290 | `a_run_256` | `([\s-])Х+([\)\]])` | `dotnet_repeat_unicode_001` | `c1f535c6682a2c79` | Open |
| 2617 | 1.14× | 667 | 586 | `pattern_text` | `(?i)(?:^\|\s)MAXVALUE\s+(-?\d+)` | `go_alternation_unicode_anchored_003` | `c09b41d260789b3e` | Open |
| 2618 | 1.14× | 157 | 138 | `empty` | `(?:\/subscriptions\/)([-\w\._\(\)]+){1}` | `dotnet_repeat_unicode_002` | `621d18734245e4a4` | Open |
| 2619 | 1.14× | 157 | 138 | `empty` | `/temporada-(\d+)` | `dotnet_repeat_unicode_002` | `3ca31167ae834c8e` | Open |
| 2620 | 1.14× | 157 | 138 | `empty` | `(?:\/LabPlans\/)([^\/]+){1}` | `dotnet_repeat_unicode_003` | `afad898f68202788` | Open |
| 2621 | 1.14× | 157 | 138 | `empty` | `(?:\/labs\/)([^\/]+){1}` | `dotnet_repeat_unicode_003` | `ca19b02afd5f4a95` | Open |
| 2622 | 1.14× | 157 | 138 | `empty` | `\[QUESTION\](?<question>.+)` | `dotnet_repeat_unicode_003` | `d59e01085322b5be` | Open |
| 2623 | 1.14× | 157 | 138 | `empty` | `(?:\/resourceGroups\/)([-\w\._\(\)]+){1}` | `dotnet_repeat_unicode_003` | `dc5eeaa41f310a54` | Open |
| 2624 | 1.14× | 157 | 138 | `empty` | `(?:\/schedules\/)([^\/]+){1}` | `dotnet_repeat_unicode_003` | `f08967fbb5ea241d` | Open |
| 2625 | 1.14× | 157 | 138 | `empty` | `(?:\/users\/)([^\/]+){1}` | `dotnet_repeat_unicode_003` | `cb433ca82422228b` | Open |
| 2626 | 1.14× | 14,385 | 12,652 | `literal_dense` | `(?i)(pass(word\|phrase\|code)?\|pin)` | `go_alternation_unicode_000` | `c1ec70e12bcb845b` | Open |
| 2627 | 1.14× | 2,881 | 2,537 | `a_run_256` | `\w+[+-]?\d+.*$` | `dotnet_repeat_unicode_anchored_004` | `9ec4c21c308ae83d` | Open |
| 2628 | 1.14× | 3,188 | 2,808 | `space_run` | `Invalid Attribute Combination` | `go_literal_ascii_000` | `228cfbb90a42b1a7` | Open |
| 2629 | 1.13× | 3,075 | 2,714 | `literal_dense` | `(/providers/Microsoft\.Management/managementGroups/[^?/]+)\?api-version` | `dotnet_repeat_unicode_000` | `5346d2ad0af4d3df` | Open |
| 2630 | 1.13× | 3,075 | 2,714 | `newline_run` | `(/providers/Microsoft\.Management/managementGroups/[^?/]+)\?api-version` | `dotnet_repeat_unicode_000` | `5346d2ad0af4d3df` | Open |
| 2631 | 1.13× | 3,075 | 2,714 | `space_run` | `(/providers/Microsoft\.Management/managementGroups/[^?/]+)\?api-version` | `dotnet_repeat_unicode_000` | `5346d2ad0af4d3df` | Open |
| 2632 | 1.13× | 3,075 | 2,714 | `zero_run` | `(/providers/Microsoft\.Management/managementGroups/[^?/]+)\?api-version` | `dotnet_repeat_unicode_000` | `5346d2ad0af4d3df` | Open |
| 2633 | 1.13× | 3,085 | 2,723 | `literal_sparse` | `(/providers/Microsoft\.Management/managementGroups/[^?/]+)\?api-version` | `dotnet_repeat_unicode_000` | `5346d2ad0af4d3df` | Open |
| 2634 | 1.13× | 2,612 | 2,306 | `a_run_256` | `^(.*\s.*?)(\\*)$` | `dotnet_repeat_unicode_anchored_000` | `d36b0318c3209105` | Open |
| 2635 | 1.13× | 2,607 | 2,302 | `a_run_256` | `([\s-])Х+([\s\)\]])` | `dotnet_repeat_unicode_001` | `c6d29849cd1e1e3c` | Open |
| 2636 | 1.13× | 2,607 | 2,302 | `a_run_256` | `(?im)\s+(where\|group\s+by\|having\|order\|limit\|with)\s+?` | `go_alternation_unicode_000` | `3de74207e45bbd8a` | Open |
| 2637 | 1.13× | 15,336 | 13,544 | `literal_sparse` | `(?i)(sk-[a-zA-Z0-9]{8,}\|sk_live_[a-zA-Z0-9]+\|Bearer\s+[a-zA-Z0-9._\-]+\|(?:key\|token)=[a-zA-Z0-9._\-]+)` | `go_alternation_unicode_000` | `bae33f2877b4e2f1` | Open |
| 2638 | 1.13× | 2,605 | 2,302 | `a_run_256` | `(?im)\s+(full\s+outer\s+join\|left\s+outer\s+join\|right\s+outer\s+join\|full\s+join\|cross\s+join\|inner\s+join\|outer\s+join\|left\s+join\|right\s+join\|join)\s+?` | `go_alternation_unicode_000` | `b369c225a432204b` | Open |
| 2639 | 1.13× | 2,605 | 2,302 | `a_run_256` | `(?is)\s+(?:LANGUAGE\|AS\|SET\|SECURITY\|STABLE\|IMMUTABLE\|VOLATILE\|STRICT\|PARALLEL\|COST\|ROWS\|WINDOW\|LEAKPROOF\|CALLED\|RETURNS)\b` | `go_alternation_unicode_anchored_003` | `a7b16cd7398b8379` | Open |
| 2640 | 1.13× | 3,176 | 2,808 | `newline_run` | `"EventType":"client_` | `go_literal_ascii_000` | `1c072caa1fdffb55` | Open |
| 2641 | 1.13× | 3,176 | 2,808 | `zero_run` | `"EventType":"client_` | `go_literal_ascii_000` | `1c072caa1fdffb55` | Open |
| 2642 | 1.13× | 900,130 | 795,878 | `unicode_prose` | `(?<name>.*)` | `dotnet_repeat_unicode_000` | `58e8abbc95695942` | Open |
| 2643 | 1.13× | 4,054 | 3,585 | `literal_dense` | `` ["$`\\!] `` | `dotnet_class_ascii_000` | `3501ca187a0a49e6` | Open |
| 2644 | 1.13× | 3,176 | 2,809 | `literal_sparse` | `"EventType":"client_` | `go_literal_ascii_000` | `1c072caa1fdffb55` | Open |
| 2645 | 1.13× | 33,082 | 29,261 | `ascii_prose` | `(?i)token\|key\|secret\|password\|cookie\|auth` | `go_alternation_unicode_002` | `6572e78909d740c1` | Open |
| 2646 | 1.13× | 3,170 | 2,808 | `space_run` | `"EventType":"client_` | `go_literal_ascii_000` | `1c072caa1fdffb55` | Open |
| 2647 | 1.13× | 3,170 | 2,808 | `newline_run` | `already being monitored` | `go_literal_ascii_001` | `e1b970ad5ae93bff` | Open |
| 2648 | 1.13× | 3,170 | 2,808 | `zero_run` | `already being monitored` | `go_literal_ascii_001` | `e1b970ad5ae93bff` | Open |
| 2649 | 1.13× | 501 | 444 | `a_run_256` | `\+{2,}` | `dotnet_repeat_ascii_000` | `bd22182381786f56` | Open |
| 2650 | 1.13× | 2,169 | 1,923 | `a_run_4096` | `[\\/:*?<>]` | `go_class_ascii_000` | `ebe3242ffe3ab529` | Open |
| 2651 | 1.13× | 427 | 379 | `pattern_text` | `PlayEpisode\('(?<id>\d+)(?<season>\d{3})(?<episode>\d{3})'\)` | `dotnet_repeat_unicode_002` | `82a33d447e626935` | Open |
| 2652 | 1.13× | 429 | 381 | `pattern_text` | `!\[([^\]]*Hero[^\]]*)\]\(([^)]+)\)` | `dotnet_repeat_unicode_002` | `cb5ae1975e880923` | Open |
| 2653 | 1.13× | 7,158 | 6,359 | `ascii_prose` | `/capitulo-(\d+)(-al-(\d+))?` | `dotnet_nested_repeat_unicode_001` | `69c1fa65f827f205` | Open |
| 2654 | 1.12× | 2,589 | 2,302 | `a_run_256` | `\p{Pd}` | `dotnet_class_unicode_000` | `1b5f3ab0bac3df55` | Open |
| 2655 | 1.12× | 316 | 281 | `pattern_text` | `[\r\n\t\u0085\u2028\u2029]` | `dotnet_class_unicode_000` | `974e694edb880b78` | Open |
| 2656 | 1.12× | 48,758 | 43,372 | `alternating` | `(?i)token\|key\|secret\|password\|cookie\|auth` | `go_alternation_unicode_002` | `6572e78909d740c1` | Open |
| 2657 | 1.12× | 3,290 | 2,929 | `literal_sparse` | `\&xl=(?<size>\d+)` | `dotnet_repeat_unicode_002` | `0f73a5fbee7e3fb2` | Open |
| 2658 | 1.12× | 155 | 138 | `empty` | `(?:(?:TV-)\|(?:ТВ-))(\d+)` | `dotnet_alternation_unicode_000` | `42682475e8dcc495` | Open |
| 2659 | 1.12× | 729 | 650 | `pattern_text` | `(<img\b[^>]*?)\s+srcset\s*=\s*(?:"[^"]*"\|'[^']*'\|[^\s>]+)` | `dotnet_alternation_unicode_anchored_000` | `45bb3ebd3039290c` | Open |
| 2660 | 1.12× | 6,515 | 5,810 | `ascii_prose` | `(/providers/Microsoft\.Management/managementGroups/[^?/]+)\?api-version` | `dotnet_repeat_unicode_000` | `5346d2ad0af4d3df` | Open |
| 2661 | 1.12× | 6,595 | 5,882 | `unicode_prose` | `(/providers/Microsoft\.Management/managementGroups/[^?/]+)\?api-version` | `dotnet_repeat_unicode_000` | `5346d2ad0af4d3df` | Open |
| 2662 | 1.12× | 3,141 | 2,808 | `space_run` | `already being monitored` | `go_literal_ascii_001` | `e1b970ad5ae93bff` | Open |
| 2663 | 1.12× | 9,475 | 8,474 | `alternating` | `(/providers/Microsoft\.Management/managementGroups/[^?/]+)\?api-version` | `dotnet_repeat_unicode_000` | `5346d2ad0af4d3df` | Open |
| 2664 | 1.12× | 1,159 | 1,037 | `pattern_text` | `(?i)\b((WS))\b` | `go_class_unicode_anchored_000` | `463513a047c69836` | Open |
| 2665 | 1.12× | 486 | 435 | `a_run_256` | `tt(\d+)` | `dotnet_repeat_unicode_003` | `ba40a0675615148f` | Open |
| 2666 | 1.12× | 1,374 | 1,230 | `pattern_text` | ` ^if \| if  ` | `go_alternation_ascii_anchored_001` | `ef2d7e7e46dce06f` | Open |
| 2667 | 1.12× | 3,134 | 2,808 | `literal_sparse` | `is not deployed on server` | `go_literal_ascii_001` | `c3a481bfdf109e3a` | Open |
| 2668 | 1.12× | 3,134 | 2,808 | `newline_run` | `is not deployed on server` | `go_literal_ascii_001` | `c3a481bfdf109e3a` | Open |
| 2669 | 1.12× | 3,134 | 2,808 | `zero_run` | `is not deployed on server` | `go_literal_ascii_001` | `c3a481bfdf109e3a` | Open |
| 2670 | 1.12× | 154 | 138 | `empty` | `\$\{(?<var>[\w.]+)\}` | `dotnet_repeat_unicode_003` | `a7ececbeeebc428c` | Open |
| 2671 | 1.12× | 3,133 | 2,808 | `literal_sparse` | `Error: Unable to create SLO` | `go_literal_ascii_000` | `5eb3aeff7c6084a7` | Open |
| 2672 | 1.12× | 3,133 | 2,808 | `newline_run` | `Error: Unable to create SLO` | `go_literal_ascii_000` | `5eb3aeff7c6084a7` | Open |
| 2673 | 1.12× | 3,133 | 2,808 | `zero_run` | `Error: Unable to create SLO` | `go_literal_ascii_000` | `5eb3aeff7c6084a7` | Open |
| 2674 | 1.12× | 463 | 415 | `unicode_prose` | `^\w+([.-]\w+)*$` | `dotnet_nested_repeat_unicode_anchored_000` | `7bfa14279a48a46b` | Open |
| 2675 | 1.11× | 3,129 | 2,808 | `literal_sparse` | `lines elided \(caveman\)` | `go_literal_ascii_000` | `01495155c73b0dad` | Open |
| 2676 | 1.11× | 3,129 | 2,808 | `newline_run` | `lines elided \(caveman\)` | `go_literal_ascii_000` | `01495155c73b0dad` | Open |
| 2677 | 1.11× | 3,129 | 2,808 | `zero_run` | `lines elided \(caveman\)` | `go_literal_ascii_000` | `01495155c73b0dad` | Open |
| 2678 | 1.11× | 20,995 | 18,842 | `a_run_65536` | `(/providers/Microsoft\.Management/managementGroups/[^?/]+)\?api-version` | `dotnet_repeat_unicode_000` | `5346d2ad0af4d3df` | Open |
| 2679 | 1.11× | 109,814 | 98,668 | `a_run_65536` | `(?i)token\|key\|secret\|password\|cookie\|auth` | `go_alternation_unicode_002` | `6572e78909d740c1` | Open |
| 2680 | 1.11× | 1,726,992 | 1,551,746 | `ascii_prose` | `(^\|[^0-9A-Za-z_])` | `go_alternation_unicode_anchored_000` | `1ecf34f6b53f68f1` | Open |
| 2681 | 1.11× | 609 | 549 | `pattern_text` | `^(.*)\[(.*)\](.*)$` | `dotnet_repeat_unicode_anchored_000` | `c89008ab459bfb34` | Open |
| 2682 | 1.11× | 549 | 495 | `pattern_text` | `Cap\.\s*([\d_]+)` | `dotnet_repeat_unicode_005` | `166655c33e1c778f` | Open |
| 2683 | 1.11× | 3,113 | 2,808 | `space_run` | `Error: Unable to create SLO` | `go_literal_ascii_000` | `5eb3aeff7c6084a7` | Open |
| 2684 | 1.11× | 3,113 | 2,808 | `literal_sparse` | `doesn't have managed` | `go_literal_ascii_001` | `e0168a604794eed4` | Open |
| 2685 | 1.11× | 3,113 | 2,808 | `newline_run` | `doesn't have managed` | `go_literal_ascii_001` | `e0168a604794eed4` | Open |
| 2686 | 1.11× | 3,113 | 2,808 | `zero_run` | `doesn't have managed` | `go_literal_ascii_001` | `e0168a604794eed4` | Open |
| 2687 | 1.11× | 3,112 | 2,808 | `space_run` | `is not deployed on server` | `go_literal_ascii_001` | `c3a481bfdf109e3a` | Open |
| 2688 | 1.11× | 3,007 | 2,714 | `literal_dense` | `Microsoft Visual Studio Solution File, Format Version (\d?\d.\d\d)` | `dotnet_repeat_unicode_002` | `5293d1378c4ecf57` | Open |
| 2689 | 1.11× | 3,110 | 2,808 | `newline_run` | `in an environment group` | `go_literal_ascii_001` | `f242c184b99d4623` | Open |
| 2690 | 1.11× | 3,110 | 2,808 | `zero_run` | `in an environment group` | `go_literal_ascii_001` | `f242c184b99d4623` | Open |
| 2691 | 1.11× | 3,109 | 2,808 | `newline_run` | `requires Dataverse to be` | `go_literal_ascii_000` | `14d6705f4ce58cb6` | Open |
| 2692 | 1.11× | 3,109 | 2,808 | `zero_run` | `requires Dataverse to be` | `go_literal_ascii_000` | `14d6705f4ce58cb6` | Open |
| 2693 | 1.11× | 3,109 | 2,809 | `literal_sparse` | `requires Dataverse to be` | `go_literal_ascii_000` | `14d6705f4ce58cb6` | Open |
| 2694 | 1.11× | 29,751 | 26,883 | `a_run_65536` | `` ["$`\\!] `` | `dotnet_class_ascii_000` | `3501ca187a0a49e6` | Open |
| 2695 | 1.11× | 3,095 | 2,799 | `literal_dense` | `Invalid Attribute Combination` | `go_literal_ascii_000` | `228cfbb90a42b1a7` | Open |
| 2696 | 1.10× | 3,100 | 2,808 | `space_run` | `lines elided \(caveman\)` | `go_literal_ascii_000` | `01495155c73b0dad` | Open |
| 2697 | 1.10× | 3,100 | 2,808 | `literal_sparse` | `Missing required argument` | `go_literal_ascii_001` | `c9808ca3520ba7af` | Open |
| 2698 | 1.10× | 3,100 | 2,808 | `newline_run` | `Missing required argument` | `go_literal_ascii_001` | `c9808ca3520ba7af` | Open |
| 2699 | 1.10× | 3,100 | 2,808 | `zero_run` | `Missing required argument` | `go_literal_ascii_001` | `c9808ca3520ba7af` | Open |
| 2700 | 1.10× | 24,557 | 22,260 | `unicode_prose` | `[/\\]((?:\.\.\|node_modules)[/\\][\w@][\w@./\\-]*)` | `go_alternation_unicode_000` | `2b6c5bc828fa1a3a` | Open |
| 2701 | 1.10× | 771 | 700 | `pattern_text` | `Duration: (?<Duration>\d{2}:\d{2}:\d{2}\.\d{2}),.+?start: (?<Start>\d+\.\d+),.+?bitrate: (?<Bitrate>\d+) kb/s` | `dotnet_repeat_unicode_002` | `6326d146c959fbc9` | Open |
| 2702 | 1.0989× | 2,233 | 2,032 | `a_run_4096` | `(\&\|\:\|\\\|\/)+` | `dotnet_repeat_ascii_000` | `024d4e046224fd44` | Open |
| 2703 | 1.0984× | 603 | 549 | `pattern_text` | `S(\d+)(?:E\d*)` | `dotnet_repeat_unicode_003` | `b3c4e7fb3f73c4cb` | Open |
| 2704 | 1.0972× | 3,081 | 2,808 | `space_run` | `in an environment group` | `go_literal_ascii_001` | `f242c184b99d4623` | Open |
| 2705 | 1.0969× | 3,080 | 2,808 | `space_run` | `requires Dataverse to be` | `go_literal_ascii_000` | `14d6705f4ce58cb6` | Open |
| 2706 | 1.0969× | 3,080 | 2,808 | `space_run` | `doesn't have managed` | `go_literal_ascii_001` | `e0168a604794eed4` | Open |
| 2707 | 1.0969× | 3,080 | 2,808 | `space_run` | `Missing required argument` | `go_literal_ascii_001` | `c9808ca3520ba7af` | Open |
| 2708 | 1.0967× | 674,995 | 615,473 | `unicode_prose` | `([a-zA-Z]+)(([0-9]+)(x([0-9]+))?)?` | `go_nested_repeat_ascii_000` | `a0421b3c28595781` | Open |
| 2709 | 1.0958× | 1,067,579 | 974,213 | `unicode_prose` | `(\s\|^\|\(\|\[)` | `go_alternation_unicode_anchored_000` | `392ca2f93290d650` | Open |
| 2710 | 1.0958× | 6,600 | 6,023 | `literal_sparse` | `((?:\b\|_)(?:IMAX\|3D\|SDR\|HDR\|DV)(?:\b\|_))` | `dotnet_alternation_ascii_anchored_000` | `7a3bcbf00509f5c5` | Open |
| 2711 | 1.0957× | 13,047 | 11,907 | `alternating` | `` ["$`\\!] `` | `dotnet_class_ascii_000` | `3501ca187a0a49e6` | Open |
| 2712 | 1.0954× | 746 | 681 | `pattern_text` | `\$\{(?<braced>[^}]+)\}\|\$(?<bare>\w+)` | `dotnet_alternation_unicode_001` | `855804d349e7955e` | Open |
| 2713 | 1.0949× | 20,579 | 18,795 | `a_run_65536` | `\.S\d+\.Special\.(?<episodetitle>.+?)(?:\.(?:720p\|1080p\|2160p\|HDTV\|WEB\|WEBRip\|WEB-DL)\.\|$)` | `dotnet_alternation_unicode_anchored_001` | `bc9578b73692fb12` | Open |
| 2714 | 1.0949× | 704 | 643 | `pattern_text` | `\[(Fail\|Panic!)\] (?P<class>.*) \[[\w]+\] (?P<name>.*)` | `go_alternation_unicode_001` | `876a7b4f21c18b1f` | Open |
| 2715 | 1.0942× | 151 | 138 | `empty` | `,\r\n\s+}` | `dotnet_repeat_unicode_005` | `841f2989699ac426` | Open |
| 2716 | 1.0941× | 442 | 404 | `unicode_prose` | `^[\S]+$` | `dotnet_repeat_unicode_anchored_001` | `b4553aa67e910d69` | Open |
| 2717 | 1.0920× | 558 | 511 | `pattern_text` | `(?:/\|t\.)rss\?.+$` | `dotnet_alternation_unicode_anchored_001` | `c734b44848bff3ce` | Open |
| 2718 | 1.0919× | 15,156 | 13,881 | `literal_sparse` | `(?i)token\|key\|secret\|password\|cookie\|auth` | `go_alternation_unicode_002` | `6572e78909d740c1` | Open |
| 2719 | 1.0915× | 3,065 | 2,808 | `literal_sparse` | `Invalid Import ID` | `go_literal_ascii_000` | `1cf30b4d94f548ba` | Open |
| 2720 | 1.0910× | 935 | 857 | `pattern_text` | `(?is)\s+ENCODE\s+(?:AUTO\|RAW\|AZ64\|BYTEDICT\|DELTA\|DELTA32K\|LZO\|MOSTLY8\|MOSTLY16\|MOSTLY32\|RUNLENGTH\|TEXT255\|TEXT32K\|ZSTD)\b` | `go_alternation_unicode_anchored_003` | `af64542ec7d7d4ac` | Open |
| 2721 | 1.0909× | 636 | 583 | `pattern_text` | `(?<min>\d+(\.\d+)?)\s*<>\s*(?<max>\d+(\.\d+)?)` | `dotnet_nested_repeat_unicode_000` | `dd6e149cb1c93453` | Open |
| 2722 | 1.0908× | 3,063 | 2,808 | `literal_dense` | `Error: Unable to create SLO` | `go_literal_ascii_000` | `5eb3aeff7c6084a7` | Open |
| 2723 | 1.0902× | 6,936 | 6,362 | `ascii_prose` | `/\*!\s*bundlerFriendlyImports\s*\*/` | `dotnet_repeat_unicode_005` | `ccccfa7a524bc409` | Open |
| 2724 | 1.0901× | 3,182 | 2,919 | `literal_dense` | `(srcset)\s*=\s*"(content/[^"]+)"` | `dotnet_repeat_unicode_001` | `dbcb4d778bf40bd1` | Open |
| 2725 | 1.0894× | 162,442 | 149,118 | `ascii_prose` | `(\d+(?:\.\d*)?\|\.\d+)e(-?\d+)` | `dotnet_nested_repeat_unicode_000` | `1f309b4ea95096f2` | Open |
| 2726 | 1.0891× | 7,016 | 6,442 | `unicode_prose` | `/\*!\s*bundlerFriendlyImports\s*\*/` | `dotnet_repeat_unicode_005` | `ccccfa7a524bc409` | Open |
| 2727 | 1.0887× | 528 | 485 | `pattern_text` | `\$([1-9])` | `go_class_ascii_000` | `2783f540b1bcbc33` | Open |
| 2728 | 1.0867× | 8,871 | 8,163 | `unicode_prose` | `` ["$`\\!] `` | `dotnet_class_ascii_000` | `3501ca187a0a49e6` | Open |
| 2729 | 1.0864× | 8,755 | 8,059 | `ascii_prose` | `` ["$`\\!] `` | `dotnet_class_ascii_000` | `3501ca187a0a49e6` | Open |
| 2730 | 1.0859× | 31,669 | 29,164 | `ascii_prose` | `(?i)(pass(word\|phrase\|code)?\|pin)` | `go_alternation_unicode_000` | `c1ec70e12bcb845b` | Open |
| 2731 | 1.0855× | 419 | 386 | `literal_dense` | `(?i)(^\|/)(desktop\.ini\|thumbs\.db\|\.ds_store\|icon\r\|\.dropbox\|\.dropbox.attr)$` | `go_alternation_unicode_anchored_000` | `dcced7f0f8e4ce1f` | Open |
| 2732 | 1.0854× | 394 | 363 | `a_run_256` | `[\u0060\u00B4\u2018\u2019]` | `dotnet_class_unicode_000` | `24a515f55fc63aac` | Open |
| 2733 | 1.0844× | 161,711 | 149,118 | `ascii_prose` | `(?m)^\s*(?:tcp6\|udp6)\s+.*\s+` | `go_alternation_unicode_anchored_002` | `488211e675e6da2f` | Open |
| 2734 | 1.0830× | 392,427 | 362,336 | `ascii_prose` | `([a-fA-F0-9]{9,}\|([^\/])+\.([^\/]){2,}\|((n\|k\|u\|L\|t\|S)[a-zA-Z0-9]{5,}(CNTRL\|Djz1H\|LV5CY\|mxgaY\|jNy1b))\|(([^\/])+\@passkey))` | `go_alternation_unicode_000` | `36f82b26127026e4` | Open |
| 2735 | 1.0829× | 3,161 | 2,919 | `literal_dense` | `#define V8_BUILD_NUMBER (\d+)` | `dotnet_repeat_unicode_003` | `ed4827d0f9e2d0da` | Open |
| 2736 | 1.0829× | 3,161 | 2,919 | `literal_sparse` | `#define V8_BUILD_NUMBER (\d+)` | `dotnet_repeat_unicode_003` | `ed4827d0f9e2d0da` | Open |
| 2737 | 1.0829× | 3,161 | 2,919 | `newline_run` | `#define V8_BUILD_NUMBER (\d+)` | `dotnet_repeat_unicode_003` | `ed4827d0f9e2d0da` | Open |
| 2738 | 1.0829× | 3,161 | 2,919 | `zero_run` | `#define V8_BUILD_NUMBER (\d+)` | `dotnet_repeat_unicode_003` | `ed4827d0f9e2d0da` | Open |
| 2739 | 1.0798× | 541 | 501 | `pattern_text` | `\$(r\|g\|b)1(?:\{(\d+)\})?` | `dotnet_nested_repeat_unicode_000` | `ee4ffaf9d203d86d` | Open |
| 2740 | 1.0798× | 582 | 539 | `pattern_text` | `(\.\d{7})\d+` | `dotnet_repeat_unicode_000` | `df38c9efab4d0bc2` | Open |
| 2741 | 1.0788× | 3,149 | 2,919 | `space_run` | `#define V8_BUILD_NUMBER (\d+)` | `dotnet_repeat_unicode_003` | `ed4827d0f9e2d0da` | Open |
| 2742 | 1.0783× | 6,943 | 6,439 | `unicode_prose` | `\&xl=(?<size>\d+)` | `dotnet_repeat_unicode_002` | `0f73a5fbee7e3fb2` | Open |
| 2743 | 1.0762× | 3,022 | 2,808 | `literal_dense` | `Invalid Import ID` | `go_literal_ascii_000` | `1cf30b4d94f548ba` | Open |
| 2744 | 1.0750× | 9,059 | 8,427 | `alternating` | `\.S\d+\.Special\.(?<episodetitle>.+?)(?:\.(?:720p\|1080p\|2160p\|HDTV\|WEB\|WEBRip\|WEB-DL)\.\|$)` | `dotnet_alternation_unicode_anchored_001` | `bc9578b73692fb12` | Open |
| 2745 | 1.0749× | 6,835 | 6,359 | `ascii_prose` | `\&xl=(?<size>\d+)` | `dotnet_repeat_unicode_002` | `0f73a5fbee7e3fb2` | Open |
| 2746 | 1.0735× | 716 | 667 | `pattern_text` | `license.txt` | `dotnet_class_unicode_000` | `ceecb92520384912` | Open |
| 2747 | 1.0725× | 148 | 138 | `empty` | `(?i)mutually exclusive\|conflicting` | `go_alternation_unicode_002` | `107bcd072cc92f93` | Open |
| 2748 | 1.0718× | 1,642,944 | 1,532,817 | `alternating` | `(\s\|^\|\(\|\[)` | `go_alternation_unicode_anchored_000` | `392ca2f93290d650` | Open |
| 2749 | 1.0679× | 6,231 | 5,835 | `unicode_prose` | `\bno\s+(?:argument\|parameter\|param\|filter\|identifier\|id)\b[^.\n]*\bprovided\b` | `go_alternation_unicode_anchored_002` | `79a80971cfc654f8` | Open |
| 2750 | 1.0667× | 3,838 | 3,598 | `literal_sparse` | `` ["$`\\!] `` | `dotnet_class_ascii_000` | `3501ca187a0a49e6` | Open |
| 2751 | 1.0659× | 3,121 | 2,928 | `literal_dense` | `Id="[^"]*"` | `dotnet_repeat_unicode_005` | `55a50d76e11710fb` | Open |
| 2752 | 1.0639× | 179,636,635 | 168,840,942 | `unicode_prose` | `\b[\w']*\b` | `dotnet_repeat_unicode_anchored_004` | `a5abedb3ec3b7de3` | Open |
| 2753 | 1.0636× | 31,656 | 29,763 | `ascii_prose` | `(?i)(?:please\s+wait\|try\s+again\s+in\|retry\s+after)\s+(\d+)\s*(?:seconds?\|secs?\|s)\b` | `go_alternation_unicode_anchored_003` | `d99ab5d40de9281e` | Open |
| 2754 | 1.0630× | 2,985 | 2,808 | `literal_dense` | `already being monitored` | `go_literal_ascii_001` | `e1b970ad5ae93bff` | Open |
| 2755 | 1.0630× | 2,985 | 2,808 | `literal_dense` | `is not deployed on server` | `go_literal_ascii_001` | `c3a481bfdf109e3a` | Open |
| 2756 | 1.0628× | 10,830 | 10,190 | `literal_sparse` | `(?i)\b((PROPER))\b` | `go_class_ascii_anchored_000` | `dd9d9c3aa8959a86` | Open |
| 2757 | 1.0625× | 561 | 528 | `pattern_text` | `\d+(\.\d+)+` | `dotnet_nested_repeat_unicode_000` | `b0e173274f5ede81` | Open |
| 2758 | 1.0623× | 6,840 | 6,439 | `unicode_prose` | `(srcset)\s*=\s*"(content/[^"]+)"` | `dotnet_repeat_unicode_001` | `dbcb4d778bf40bd1` | Open |
| 2759 | 1.0616× | 9,896 | 9,322 | `alternating` | `/\*!\s*bundlerFriendlyImports\s*\*/` | `dotnet_repeat_unicode_005` | `ccccfa7a524bc409` | Open |
| 2760 | 1.0613× | 8,659 | 8,159 | `zero_run` | `\b(((?:19[0-9]\|20[0-9])[0-9]))\b` | `go_alternation_ascii_anchored_000` | `1477c669d73cf4e5` | Open |
| 2761 | 1.0612× | 468 | 441 | `pattern_text` | `^.*\-(.*)$` | `dotnet_repeat_unicode_anchored_001` | `039713f7da5b3fa3` | Open |
| 2762 | 1.0608× | 6,755 | 6,368 | `ascii_prose` | `name="(?<name>[^"]+)"` | `dotnet_repeat_unicode_003` | `0e4ebaa0d8cb8243` | Open |
| 2763 | 1.0602× | 2,977 | 2,808 | `literal_sparse` | `Error creating service` | `go_literal_ascii_001` | `f58086b2d6e72f4f` | Open |
| 2764 | 1.0602× | 2,977 | 2,808 | `newline_run` | `Error creating service` | `go_literal_ascii_001` | `f58086b2d6e72f4f` | Open |
| 2765 | 1.0602× | 2,977 | 2,808 | `zero_run` | `Error creating service` | `go_literal_ascii_001` | `f58086b2d6e72f4f` | Open |
| 2766 | 1.0599× | 6,740 | 6,359 | `ascii_prose` | `(srcset)\s*=\s*"(content/[^"]+)"` | `dotnet_repeat_unicode_001` | `dbcb4d778bf40bd1` | Open |
| 2767 | 1.0595× | 2,975 | 2,808 | `literal_dense` | `lines elided \(caveman\)` | `go_literal_ascii_000` | `01495155c73b0dad` | Open |
| 2768 | 1.0591× | 157,913 | 149,106 | `ascii_prose` | `\b[A-Z][A-Z0-9]{2,}(?:_[A-Z0-9]+)*\b` | `go_nested_repeat_ascii_anchored_001` | `71e6c65ba3730f8d` | Open |
| 2769 | 1.0590× | 6,179 | 5,835 | `unicode_prose` | `\.S\d+\.Special\.(?<episodetitle>.+?)(?:\.(?:720p\|1080p\|2160p\|HDTV\|WEB\|WEBRip\|WEB-DL)\.\|$)` | `dotnet_alternation_unicode_anchored_001` | `bc9578b73692fb12` | Open |
| 2770 | 1.0583× | 6,099 | 5,763 | `ascii_prose` | `\.S\d+\.Special\.(?<episodetitle>.+?)(?:\.(?:720p\|1080p\|2160p\|HDTV\|WEB\|WEBRip\|WEB-DL)\.\|$)` | `dotnet_alternation_unicode_anchored_001` | `bc9578b73692fb12` | Open |
| 2771 | 1.0580× | 2,971 | 2,808 | `literal_dense` | `requires Dataverse to be` | `go_literal_ascii_000` | `14d6705f4ce58cb6` | Open |
| 2772 | 1.0579× | 530 | 501 | `pattern_text` | `(<\s*/?\s*\w+[^>]*?/?>)` | `dotnet_repeat_unicode_000` | `d5777cfd3a651ac1` | Open |
| 2773 | 1.0577× | 2,970 | 2,808 | `newline_run` | `Invalid Import ID` | `go_literal_ascii_000` | `1cf30b4d94f548ba` | Open |
| 2774 | 1.0577× | 2,970 | 2,808 | `zero_run` | `Invalid Import ID` | `go_literal_ascii_000` | `1cf30b4d94f548ba` | Open |
| 2775 | 1.0574× | 534 | 505 | `pattern_text` | `\%(?<var>[\w.]+)(\?\?(?<default>[\w.]+))?` | `dotnet_nested_repeat_unicode_001` | `e4b3ac54a19e7794` | Open |
| 2776 | 1.0573× | 2,969 | 2,808 | `literal_dense` | `doesn't have managed` | `go_literal_ascii_001` | `e0168a604794eed4` | Open |
| 2777 | 1.0573× | 390,357 | 369,190 | `zero_run` | `^(?P<analogValue>-?[0-9.]+)\s(?P<analogUnit>.*)\|(?P<status>.+)\|^$` | `go_alternation_unicode_anchored_004` | `85d92b32cb05aa65` | Open |
| 2778 | 1.0560× | 6,809 | 6,448 | `unicode_prose` | `cache[ ]*["]([^"]*)["]` | `dotnet_repeat_unicode_006` | `5699c1726b9ed124` | Open |
| 2779 | 1.0552× | 2,963 | 2,808 | `literal_sparse` | `MATRIX_FAN_OUT_CONCURRENCY` | `go_literal_ascii_000` | `4d1a1eec849198b1` | Open |
| 2780 | 1.0552× | 2,963 | 2,808 | `newline_run` | `MATRIX_FAN_OUT_CONCURRENCY` | `go_literal_ascii_000` | `4d1a1eec849198b1` | Open |
| 2781 | 1.0552× | 2,963 | 2,808 | `zero_run` | `MATRIX_FAN_OUT_CONCURRENCY` | `go_literal_ascii_000` | `4d1a1eec849198b1` | Open |
| 2782 | 1.0547× | 984 | 933 | `pattern_text` | `\bEpisode (\d+)\b` | `dotnet_repeat_unicode_anchored_004` | `3627331a2c39131e` | Open |
| 2783 | 1.0535× | 6,709 | 6,368 | `ascii_prose` | `cache[ ]*["]([^"]*)["]` | `dotnet_repeat_unicode_006` | `5699c1726b9ed124` | Open |
| 2784 | 1.0534× | 2,958 | 2,808 | `literal_dense` | `"EventType":"client_` | `go_literal_ascii_000` | `1c072caa1fdffb55` | Open |
| 2785 | 1.0531× | 2,957 | 2,808 | `space_run` | `MATRIX_FAN_OUT_CONCURRENCY` | `go_literal_ascii_000` | `4d1a1eec849198b1` | Open |
| 2786 | 1.0531× | 2,957 | 2,808 | `space_run` | `Error creating service` | `go_literal_ascii_001` | `f58086b2d6e72f4f` | Open |
| 2787 | 1.0523× | 583 | 554 | `pattern_text` | `(?<name>.*)\((?<year>[0-9]{4})\)` | `dotnet_repeat_unicode_001` | `b6d702c3c98c7b38` | Open |
| 2788 | 1.0513× | 2,952 | 2,808 | `literal_dense` | `Missing required argument` | `go_literal_ascii_001` | `c9808ca3520ba7af` | Open |
| 2789 | 1.0508× | 683 | 650 | `pattern_text` | `-r\d007\d` | `go_class_unicode_000` | `9320c65e54c3de7b` | Open |
| 2790 | 1.0507× | 145 | 138 | `empty` | `%%([a-zA-Z0-9_]+)%%` | `dotnet_repeat_ascii_000` | `f0549ec103abc066` | Open |
| 2791 | 1.0506× | 2,950 | 2,808 | `space_run` | `Invalid Import ID` | `go_literal_ascii_000` | `1cf30b4d94f548ba` | Open |
| 2792 | 1.0503× | 6,679 | 6,359 | `ascii_prose` | `time=\s*(\d+:\d+:\d+\.\d+)\s*bitrate=` | `dotnet_repeat_unicode_005` | `ca493d0f29b3c910` | Open |
| 2793 | 1.0502× | 3,767 | 3,587 | `newline_run` | `` ["$`\\!] `` | `dotnet_class_ascii_000` | `3501ca187a0a49e6` | Open |
| 2794 | 1.0502× | 3,767 | 3,587 | `space_run` | `` ["$`\\!] `` | `dotnet_class_ascii_000` | `3501ca187a0a49e6` | Open |
| 2795 | 1.0502× | 3,767 | 3,587 | `zero_run` | `` ["$`\\!] `` | `dotnet_class_ascii_000` | `3501ca187a0a49e6` | Open |
| 2796 | 1.0502× | 6,762 | 6,439 | `unicode_prose` | `(xmlns:?[^=]*=["][^"]*["])` | `dotnet_repeat_unicode_000` | `31a4f054d7d0b267` | Open |
| 2797 | 1.0499× | 2,948 | 2,808 | `literal_dense` | `in an environment group` | `go_literal_ascii_001` | `f242c184b99d4623` | Open |
| 2798 | 1.0466× | 3,087,062 | 2,949,670 | `a_run_65536` | `^(?P<analogValue>-?[0-9.]+)\s(?P<analogUnit>.*)\|(?P<status>.+)\|^$` | `go_alternation_unicode_anchored_004` | `85d92b32cb05aa65` | Open |
| 2799 | 1.0464× | 1,350,710 | 1,290,790 | `alternating` | `^(?P<analogValue>-?[0-9.]+)\s(?P<analogUnit>.*)\|(?P<status>.+)\|^$` | `go_alternation_unicode_anchored_004` | `85d92b32cb05aa65` | Open |
| 2800 | 1.0464× | 6,654 | 6,359 | `ascii_prose` | `(xmlns:?[^=]*=["][^"]*["])` | `dotnet_repeat_unicode_000` | `31a4f054d7d0b267` | Open |
| 2801 | 1.0457× | 386,593 | 369,685 | `literal_sparse` | `^(?P<analogValue>-?[0-9.]+)\s(?P<analogUnit>.*)\|(?P<status>.+)\|^$` | `go_alternation_unicode_anchored_004` | `85d92b32cb05aa65` | Open |
| 2802 | 1.0457× | 386,070 | 369,190 | `space_run` | `^(?P<analogValue>-?[0-9.]+)\s(?P<analogUnit>.*)\|(?P<status>.+)\|^$` | `go_alternation_unicode_anchored_004` | `85d92b32cb05aa65` | Open |
| 2803 | 1.0457× | 385,693 | 368,830 | `literal_dense` | `^(?P<analogValue>-?[0-9.]+)\s(?P<analogUnit>.*)\|(?P<status>.+)\|^$` | `go_alternation_unicode_anchored_004` | `85d92b32cb05aa65` | Open |
| 2804 | 1.0448× | 193,148 | 184,870 | `a_run_4096` | `^(?P<analogValue>-?[0-9.]+)\s(?P<analogUnit>.*)\|(?P<status>.+)\|^$` | `go_alternation_unicode_anchored_004` | `85d92b32cb05aa65` | Open |
| 2805 | 1.0446× | 6,095 | 5,835 | `unicode_prose` | `tt(\d+)` | `dotnet_repeat_unicode_003` | `ba40a0675615148f` | Open |
| 2806 | 1.0434× | 1,130 | 1,083 | `pattern_text` | `(,?[_ ]+(?:or\|and)[_ ]+)\|(,[ ]*)` | `go_alternation_ascii_000` | `2371a65b07d3ebbe` | Open |
| 2807 | 1.0399× | 11,277 | 10,844 | `literal_sparse` | `(?i)\btoday(?:[\s,]+(?:at){0,1}\s*\|[\s,]*\|$)` | `dotnet_alternation_unicode_anchored_001` | `3dd347f61fb57bf7` | Open |
| 2808 | 1.0397× | 655 | 630 | `pattern_text` | `tt(\d+)` | `dotnet_repeat_unicode_003` | `ba40a0675615148f` | Open |
| 2809 | 1.0394× | 5,990 | 5,763 | `ascii_prose` | `tt(\d+)` | `dotnet_repeat_unicode_003` | `ba40a0675615148f` | Open |
| 2810 | 1.0393× | 2,012 | 1,936 | `pattern_text` | `(?si)[:+](become\|execute(?:-multi\|-silent)?\|reload(?:-sync)?\|preview\|(?:change\|bg-transform\|transform)-(?:query\|prompt\|(?:border\|list\|preview\|input\|header\|foote` … | `go_alternation_unicode_000` | `5f5af61cf9334b2f` | Open |
| 2811 | 1.0378× | 2,633 | 2,537 | `a_run_256` | `(?i:\s+as\s+\|\s+)([\w\-_\.]+)$` | `go_alternation_unicode_anchored_003` | `8391124251e8d1c3` | Open |
| 2812 | 1.0376× | 359 | 346 | `zero_run` | `\W(S\d\d?E)?\d?\d$` | `dotnet_nested_repeat_unicode_anchored_001` | `93aba063b4596c9e` | Open |
| 2813 | 1.0373× | 501 | 483 | `pattern_text` | `(?<SDKSIMPLENAME>^[^,]*),\s*Version=(?<SDKVERSION>.*)` | `dotnet_repeat_unicode_anchored_000` | `6766162d2852b55e` | Open |
| 2814 | 1.0362× | 143 | 138 | `empty` | `ln\s*\(` | `dotnet_repeat_unicode_005` | `eca121e216f63138` | Open |
| 2815 | 1.0355× | 962,567 | 929,599 | `ascii_prose` | `^(?P<analogValue>-?[0-9.]+)\s(?P<analogUnit>.*)\|(?P<status>.+)\|^$` | `go_alternation_unicode_anchored_004` | `85d92b32cb05aa65` | Open |
| 2816 | 1.0353× | 7,251 | 7,004 | `a_run_65536` | `\[(.*)(HDTV\|Bluray\|4k\|DVDRIP)(.*)\]` | `dotnet_alternation_unicode_000` | `d79c3efc040ed8df` | Open |
| 2817 | 1.0353× | 7,251 | 7,004 | `a_run_65536` | `@(namespace\|layout\|page) .+?\n` | `dotnet_alternation_unicode_000` | `a27cee3a091d98ca` | Open |
| 2818 | 1.0353× | 7,251 | 7,004 | `a_run_65536` | `\[(\d+(\+\d+)?)\s+из\s+(\d+(\+\d+)?)\]` | `dotnet_nested_repeat_unicode_000` | `df7f06610e63120a` | Open |
| 2819 | 1.0353× | 7,251 | 7,004 | `a_run_65536` | `(\([\p{IsCyrillic}\W]+)(?:\s/\s(.+?))?\)` | `dotnet_nested_repeat_unicode_000` | `c3ce1652eb86d8d3` | Open |
| 2820 | 1.0344× | 6,578 | 6,359 | `ascii_prose` | `spec\.spec\.devices\.requests\[(\d+)\]\.(deviceClassName\|selectors\|allocationMode\|count\|adminAccess\|tolerations\|derivedAttributes)` | `go_alternation_unicode_001` | `5032dd3381632c25` | Open |
| 2821 | 1.0339× | 7,251 | 7,013 | `a_run_65536` | `<(.\|\n)*?>` | `dotnet_alternation_unicode_000` | `0691fd2026bf029f` | Open |
| 2822 | 1.0339× | 7,251 | 7,013 | `a_run_65536` | `(<.+?>)` | `dotnet_repeat_unicode_000` | `03bab38b1506dc46` | Open |
| 2823 | 1.0339× | 7,251 | 7,013 | `a_run_65536` | `'((?:[^'\\]\|\\.)*)'` | `go_alternation_unicode_001` | `1db37c23e2d8e8ab` | Open |
| 2824 | 1.0339× | 7,251 | 7,013 | `a_run_65536` | `` `([A-Za-z_.][A-Za-z0-9_.-]*(?:/[A-Za-z0-9_.*-]*)*)` `` | `go_nested_repeat_ascii_000` | `49203c90b8ed8de4` | Open |
| 2825 | 1.0319× | 1,004 | 973 | `pattern_text` | `\bSeason (\d+)\b` | `dotnet_repeat_unicode_anchored_004` | `fa29d15663ddb338` | Open |
| 2826 | 1.0310× | 2,895 | 2,808 | `literal_sparse` | `client_session_end` | `go_literal_ascii_001` | `f0e5f399a977f5e3` | Open |
| 2827 | 1.0310× | 2,895 | 2,808 | `newline_run` | `client_session_end` | `go_literal_ascii_001` | `f0e5f399a977f5e3` | Open |
| 2828 | 1.0310× | 2,895 | 2,808 | `zero_run` | `client_session_end` | `go_literal_ascii_001` | `f0e5f399a977f5e3` | Open |
| 2829 | 1.0305× | 3,008 | 2,919 | `literal_dense` | `upgradeStatus = (\d)` | `go_class_unicode_000` | `e79d79279b60dc69` | Open |
| 2830 | 1.0297× | 6,548 | 6,359 | `ascii_prose` | `spec\.devices\.requests\[(\d+)\]\.(deviceClassName\|selectors\|allocationMode\|count\|adminAccess\|tolerations\|derivedAttributes)` | `go_alternation_unicode_001` | `87c049630fd8dcbc` | Open |
| 2831 | 1.0290× | 142 | 138 | `empty` | `[\r\n\t\u0085\u2028\u2029]` | `dotnet_class_unicode_000` | `974e694edb880b78` | Open |
| 2832 | 1.0290× | 142 | 138 | `empty` | `['.\u0060\u00B4\u2018\u2019]` | `dotnet_class_unicode_000` | `2591593a83f2e323` | Open |
| 2833 | 1.0290× | 142 | 138 | `empty` | `(?i)(alt-),` | `go_class_ascii_000` | `576a9f67ce31db21` | Open |
| 2834 | 1.0290× | 142 | 138 | `empty` | `(?i)<!-- more -->` | `go_class_ascii_000` | `2f5a3a162f040858` | Open |
| 2835 | 1.0288× | 2,889 | 2,808 | `space_run` | `client_session_end` | `go_literal_ascii_001` | `f0e5f399a977f5e3` | Open |
| 2836 | 1.0275× | 21,416 | 20,842 | `a_run_65536` | `/\*!\s*bundlerFriendlyImports\s*\*/` | `dotnet_repeat_unicode_005` | `ccccfa7a524bc409` | Open |
| 2837 | 1.0273× | 10,487 | 10,208 | `ascii_prose` | `source[ ]*["]([^"]*)["]` | `dotnet_repeat_unicode_006` | `a7be8f73594ca7e3` | Open |
| 2838 | 1.0256× | 2,200 | 2,145 | `literal_dense` | `[.-]` | `go_class_ascii_000` | `ccc97c661649bcba` | Open |
| 2839 | 1.0243× | 463 | 452 | `pattern_text` | `github(?:\.com)?[:/]+([^/]+)/([^/#]+?)(?:\.git)?$` | `dotnet_repeat_unicode_anchored_005` | `17ff21f379ccdef8` | Open |
| 2840 | 1.0243× | 2,990 | 2,919 | `literal_dense` | `Cap\.\s*([\d_]+)` | `dotnet_repeat_unicode_005` | `166655c33e1c778f` | Open |
| 2841 | 1.0242× | 676 | 660 | `a_run_256` | `(?<type>-thumb\|-poster\|-banner\|-fanart\|-clearart\|-discart\|-keyart\|-landscape\|-logo\|-backdrop\|-clearlogo)\.(?:png\|jpe?g)` | `dotnet_alternation_ascii_000` | `b79524782747f3c5` | Open |
| 2842 | 1.0242× | 676 | 660 | `a_run_256` | `\b(?:WEB-DL\|BRRip\|HDRip\|WEBRip\|BluRay\|Torrent\|Download)\b` | `dotnet_alternation_ascii_anchored_000` | `74db94519ac764e2` | Open |
| 2843 | 1.0237× | 388 | 379 | `pattern_text` | `password[:][ ]*["]([^"]*)["]` | `dotnet_repeat_unicode_005` | `0c8ac6a1f2762e67` | Open |
| 2844 | 1.0237× | 388 | 379 | `pattern_text` | `username[:][ ]*["]([^"]*)["]` | `dotnet_repeat_unicode_005` | `49360784bc3aca96` | Open |
| 2845 | 1.0237× | 388 | 379 | `pattern_text` | `authtype[:][ ]*["]([^"]*)["]` | `dotnet_repeat_unicode_006` | `6f4f6dc302918304` | Open |
| 2846 | 1.0237× | 15,965 | 15,596 | `a_run_65536` | `[.-]` | `go_class_ascii_000` | `ccc97c661649bcba` | Open |
| 2847 | 1.0236× | 433 | 423 | `unicode_prose` | `^(\S+)\s*$` | `dotnet_repeat_unicode_anchored_000` | `489200db57ff69f9` | Open |
| 2848 | 1.0221× | 6,509 | 6,368 | `ascii_prose` | `mountpoint="(?<mountpoint>[^"]+)"` | `dotnet_repeat_unicode_003` | `bbd6a1a34414de53` | Open |
| 2849 | 1.0214× | 2,858 | 2,798 | `literal_dense` | `MATRIX_FAN_OUT_CONCURRENCY` | `go_literal_ascii_000` | `4d1a1eec849198b1` | Open |
| 2850 | 1.0212× | 674 | 660 | `a_run_256` | `(?<role>system\|assistant\|user\|function\|developer):\s+` | `dotnet_alternation_unicode_000` | `ffc0e007a13d2b5b` | Open |
| 2851 | 1.0206× | 4,010 | 3,929 | `pattern_text` | `(?i)\b(?:token\|password\|secret\|credential\|authorization)\s*[=:]\s*\S+` | `go_alternation_unicode_anchored_003` | `9152023c7c4e614f` | Open |
| 2852 | 1.0203× | 2,865 | 2,808 | `literal_dense` | `Error creating service` | `go_literal_ascii_001` | `f58086b2d6e72f4f` | Open |
| 2853 | 1.0189× | 6,479 | 6,359 | `ascii_prose` | `portable[\d\.]*-` | `dotnet_repeat_unicode_005` | `abd8093536927775` | Open |
| 2854 | 1.0184× | 6,485 | 6,368 | `ascii_prose` | `device="(?<device>[^"]+)"` | `dotnet_repeat_unicode_003` | `294e4c441c326211` | Open |
| 2855 | 1.0184× | 6,485 | 6,368 | `ascii_prose` | `tmpdir="(?<tmpdir>[^"]+)"` | `dotnet_repeat_unicode_003` | `9e9a1b3d42c74361` | Open |
| 2856 | 1.0172× | 12,278 | 12,070 | `a_run_256` | `^(?P<analogValue>-?[0-9.]+)\s(?P<analogUnit>.*)\|(?P<status>.+)\|^$` | `go_alternation_unicode_anchored_004` | `85d92b32cb05aa65` | Open |
| 2857 | 1.0167× | 5,916 | 5,819 | `ascii_prose` | `https://github\.com/MudBlazor/MudBlazor/compare/(?<range>[^\s)]+)` | `dotnet_repeat_unicode_003` | `c69e8e812d8b177b` | Open |
| 2858 | 1.0161× | 2,966 | 2,919 | `literal_dense` | `PlayEpisode\('(?<id>\d+)(?<season>\d{3})(?<episode>\d{3})'\)` | `dotnet_repeat_unicode_002` | `82a33d447e626935` | Open |
| 2859 | 1.0149× | 6,454 | 6,359 | `ascii_prose` | `personal.[nusi]` | `go_class_unicode_000` | `14604cedaed1aa26` | Open |
| 2860 | 1.0148× | 617 | 608 | `pattern_text` | `((?<name>lib\w+)\s+(?<major>[0-9]+)\.\s*(?<minor>[0-9]+))` | `dotnet_repeat_unicode_000` | `a639353f3502132f` | Open |
| 2861 | 1.0145× | 140 | 138 | `empty` | `dbConn\.(Exec\|InsertGame\|Query\|QueryRow)\(` | `go_alternation_ascii_000` | `29b4bb7992d53470` | Open |
| 2862 | 1.0145× | 140 | 138 | `empty` | `log\.Printf\("(SetPending\|DeletePending\|AddImportedRef\|AddHeldKey)` | `go_alternation_ascii_000` | `ed7c4c2721c347cf` | Open |
| 2863 | 1.0136× | 1,271 | 1,254 | `pattern_text` | `d[rwx-]{9}\.?\s+\d+\s+\S+\s+\S+\s+\d+\s+\S+\s+\d+\s+\S+\s+(/usr/(?:bin\|lib\|libexec)[a-z0-9/_-]*)` | `go_alternation_unicode_001` | `d46b6425324ed312` | Open |
| 2864 | 1.0115× | 1,234 | 1,220 | `pattern_text` | `(?i)\b(authorization\s*[:=]\s*)(?:Bearer\|Basic)\s+[^\s,;]+` | `go_alternation_unicode_anchored_002` | `e5b77ea1da66b6a7` | Open |
| 2865 | 1.0111× | 822 | 813 | `pattern_text` | `\(\d+(?:\.\d+)?\s*(?:GB\|MB)\)` | `dotnet_nested_repeat_unicode_001` | `8605047fc9ebd264` | Open |
| 2866 | 1.0110× | 2,951 | 2,919 | `literal_dense` | `Duration:\s*(\d+:\d+:\d+\.\d+),\s*start:` | `dotnet_repeat_unicode_005` | `2f5c01989a292f2e` | Open |
| 2867 | 1.0107× | 854 | 845 | `pattern_text` | `(.*?)operations/(?<id>[a-f0-9]{8}[-]([a-f0-9]{4}[-]){3}[a-f0-9]{12})` | `dotnet_nested_repeat_unicode_000` | `17ea1aeaa97e3612` | Open |
| 2868 | 1.0101× | 1,595 | 1,579 | `pattern_text` | `(?im)\s+(full\s+outer\s+join\|left\s+outer\s+join\|right\s+outer\s+join\|full\s+join\|cross\s+join\|inner\s+join\|outer\s+join\|left\s+join\|right\s+join\|join)\s+?` | `go_alternation_unicode_000` | `b369c225a432204b` | Open |
| 2869 | 1.0093× | 435 | 431 | `pattern_text` | `open your browser on (http\S+)` | `dotnet_repeat_unicode_002` | `a0d33fc29cff735c` | Open |
| 2870 | 1.0088× | 724,957 | 718,641 | `unicode_prose` | `[a-z0-9]+\|[A-Z0-9]+[a-z0-9]*\|[0-9]+` | `dotnet_alternation_ascii_000` | `ccf85ee5e50a4c02` | Open |
| 2871 | 1.0079× | 2,688 | 2,667 | `literal_dense` | `\bno\s+(?:argument\|parameter\|param\|filter\|identifier\|id)\b[^.\n]*\bprovided\b` | `go_alternation_unicode_anchored_002` | `79a80971cfc654f8` | Open |
| 2872 | 1.0064× | 469 | 466 | `pattern_text` | `(\$\{?([a-zA-Z_][a-zA-Z0-9_]*\|[1-9])}?)` | `go_alternation_ascii_000` | `ab95ee54bd7421b4` | Open |
| 2873 | 1.0061× | 658 | 654 | `pattern_text` | `(?:Episodes?)+\s*[:]+\s*[:]*\s+(\d+(?:-\d+)?)` | `dotnet_nested_repeat_unicode_000` | `8fd03269de2a8365` | Open |
| 2874 | 1.0047× | 6,389 | 6,359 | `ascii_prose` | `open your browser on (http\S+)` | `dotnet_repeat_unicode_002` | `a0d33fc29cff735c` | Open |
| 2875 | 1.0035× | 6,381 | 6,359 | `ascii_prose` | `https?://[^\s]+` | `dotnet_repeat_unicode_006` | `193429109cf62895` | Open |
| 2876 | 1.0032× | 39,393 | 39,267 | `unicode_prose` | `[\u0060\u00B4\u2018\u2019]` | `dotnet_class_unicode_000` | `24a515f55fc63aac` | Open |
| 2877 | 1.0027× | 6,376 | 6,359 | `ascii_prose` | `(?:\/virtualMachines\/)([^\/]+){1}` | `dotnet_repeat_unicode_002` | `662a529973d9faf6` | Open |
| 2878 | 1.0024× | 6,374 | 6,359 | `ascii_prose` | `(?:\/subscriptions\/)([-\w\._\(\)]+){1}` | `dotnet_repeat_unicode_002` | `621d18734245e4a4` | Open |
| 2879 | 1.0024× | 6,374 | 6,359 | `ascii_prose` | `/temporada-(\d+)` | `dotnet_repeat_unicode_002` | `3ca31167ae834c8e` | Open |
| 2880 | 1.0024× | 6,374 | 6,359 | `ascii_prose` | `(?:\/resourceGroups\/)([-\w\._\(\)]+){1}` | `dotnet_repeat_unicode_003` | `dc5eeaa41f310a54` | Open |
| 2881 | 1.0021× | 2,824,869 | 2,818,820 | `a_run_65536` | `(?<name>.*)` | `dotnet_repeat_unicode_000` | `58e8abbc95695942` | Open |
| 2882 | 1.0019× | 1,235,973 | 1,233,668 | `alternating` | `(?<name>.*)` | `dotnet_repeat_unicode_000` | `58e8abbc95695942` | Open |
| 2883 | 1.0013× | 6,376 | 6,368 | `ascii_prose` | `(?:\/images\/)([^\/]+){1}` | `dotnet_repeat_unicode_002` | `567536f0b26f3383` | Open |
| 2884 | 1.0011× | 68,239 | 68,164 | `literal_dense` | ` HTTP/([0-9])  ` | `go_class_ascii_000` | `87e373cb3488672f` | Open |
| 2885 | 1.0010× | 43,602 | 43,558 | `literal_dense` | `OPENSSLDIR:\s*"([^"]+)"` | `dotnet_repeat_unicode_005` | `d42b199c6873e7f9` | Open |
| 2886 | 1.0009× | 6,374 | 6,368 | `ascii_prose` | `(?:\/LabPlans\/)([^\/]+){1}` | `dotnet_repeat_unicode_003` | `afad898f68202788` | Open |
| 2887 | 1.0009× | 6,374 | 6,368 | `ascii_prose` | `(?:\/labs\/)([^\/]+){1}` | `dotnet_repeat_unicode_003` | `ca19b02afd5f4a95` | Open |
| 2888 | 1.0009× | 6,374 | 6,368 | `ascii_prose` | `(?:\/schedules\/)([^\/]+){1}` | `dotnet_repeat_unicode_003` | `f08967fbb5ea241d` | Open |
| 2889 | 1.0007× | 353,259 | 353,028 | `literal_dense` | `(?<name>.*)` | `dotnet_repeat_unicode_000` | `58e8abbc95695942` | Open |
| 2890 | 1.0007× | 353,259 | 353,028 | `zero_run` | `(?<name>.*)` | `dotnet_repeat_unicode_000` | `58e8abbc95695942` | Open |
| 2891 | 1.0007× | 353,431 | 353,200 | `literal_sparse` | `(?<name>.*)` | `dotnet_repeat_unicode_000` | `58e8abbc95695942` | Open |
| 2892 | 1.0006× | 353,253 | 353,028 | `space_run` | `(?<name>.*)` | `dotnet_repeat_unicode_000` | `58e8abbc95695942` | Open |
| 2893 | 1.0004× | 16,610 | 16,604 | `ascii_prose` | `(?:\/users\/)([^\/]+){1}` | `dotnet_repeat_unicode_003` | `cb433ca82422228b` | Open |
| 2894 | 1.0003× | 16,788 | 16,783 | `unicode_prose` | `(?i)\brate[_ -]?limit\b\|\b429\b\|too many requests` | `go_alternation_unicode_anchored_004` | `70423e5c9ec71c8c` | Open |
