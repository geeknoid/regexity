// Differential corpus: `(pattern, opts, haystacks)` triples that `regexity` and
// the `regex` crate must agree on, exactly. Expected results are computed live
// from the `regex` crate at test time. Patterns using features the `regex` crate
// lacks live in `specs.rs` instead.

/// One differential case: a pattern + options, applied to several haystacks.
pub struct DiffCase {
    pub pattern: &'static str,
    pub opts: Opts,
    pub haystacks: &'static [&'static str],
}

/// A case under default options (Unicode on, case-sensitive).
const fn c(pattern: &'static str, haystacks: &'static [&'static str]) -> DiffCase {
    DiffCase { pattern, opts: Opts::DEFAULT, haystacks }
}

/// A case with explicit `unicode` / `case_insensitive` flags (other options off).
const fn cf(
    pattern: &'static str,
    unicode: bool,
    case_insensitive: bool,
    haystacks: &'static [&'static str],
) -> DiffCase {
    let mut opts = Opts::DEFAULT;
    opts.unicode = unicode;
    opts.case_insensitive = case_insensitive;
    DiffCase { pattern, opts, haystacks }
}

/// A case using POSIX bracket classes, which only the Rust, Go and PCRE
/// dialects have. The corpus otherwise defaults to `DotNet`, where
/// `[[:alpha:]]` is an ordinary set of characters rather than a class.
const fn cp(pattern: &'static str, haystacks: &'static [&'static str]) -> DiffCase {
    let mut opts = Opts::DEFAULT;
    opts.dialect = "Rust";
    DiffCase { pattern, opts, haystacks }
}

/// [`cp`] with explicit `unicode` / `case_insensitive` flags.
const fn cpf(
    pattern: &'static str,
    unicode: bool,
    case_insensitive: bool,
    haystacks: &'static [&'static str],
) -> DiffCase {
    let mut opts = Opts::DEFAULT;
    opts.dialect = "Rust";
    opts.unicode = unicode;
    opts.case_insensitive = case_insensitive;
    DiffCase { pattern, opts, haystacks }
}

#[rustfmt::skip]
pub static DIFF_CASES: &[DiffCase] = &[
    // ---- literals & escaped metacharacters -------------------------------
    c(r"abc",              &["abc", "xabcx", "ab", "abcabc", "ABC", ""]),
    c(r"a\.c",             &["a.c", "abc", "a.cx"]),
    c(r"\(\)",             &["()", "( )", "x()y"]),
    c(r"\$\^\*\+\?",       &["$^*+?", "abc"]),
    c(r"a\\b",             &[r"a\b", "ab"]),
    c(r"\t\n\r",           &["\t\n\r", "x"]),
    c(r"\x41\x42",         &["AB", "ab", "AC"]),
    c(r"\u00e9",           &["é", "e"]),
    c(r"\u0041",           &["A", "a"]),

    // ---- character classes ----------------------------------------------
    c(r"[abc]+",           &["a", "cba", "abcd", "xyz", ""]),
    c(r"[^abc]+",          &["xyz", "abc", "xaz", ""]),
    c(r"[a-z]+",           &["hello", "Hello", "ABC", "h3llo"]),
    c(r"[a-zA-Z0-9_]+",    &["snake_99", "  ", "Mix_3"]),
    c(r"[]a]+",            &["]a]", "[", "a]b"]),
    c(r"[a^]+",            &["a^a", "b"]),
    c(r"[-a]+",            &["-a-", "b"]),
    c(r"[a-]+",            &["a-a", "b"]),
    c(r"[\d.]+",           &["3.14", "1.2.3", "abc"]),
    c(r"[\w-]+",           &["co-op", "x y"]),
    // A negated **non-ASCII** char/range must not be lowered to a single-byte
    // `memchr` scan (truncating the excluded char would scan the wrong stop byte
    // and over-run the loop). Exercises the `is_ascii` guards in loop-scan.
    c(r"[^é]+",            &["abéc", "é", "abc", "ééé"]),
    c(r"[^é]*x",           &["abéx", "x", "abéxé"]),
    c(r"[^é-ê]+",          &["abécê", "êé", "abc"]),
    c(r"[^α-ω]+y",         &["abαy", "αy", "aby"]),
    cp(r"[[:alpha:]]+",     &["Word", "Word9", "9"]),
    cp(r"[[:digit:]]+",     &["2024", "20x4", "abc"]),
    cp(r"[[:alpha:][:digit:]]+", &["abc123", "abc-123"]),
    cp(r"[[:^alpha:]]+",    &["123 ", "abc", "...abc"]),
    c(r"[a-fA-F0-9]+",     &["deadBEEF00", "ghi", "0x1F"]),
    c(r"\d+",              &["123", "abc", "a1b2", ""]),
    c(r"\D+",              &["abc", "123", "a1b2"]),
    c(r"\w+",              &["snake_99", "  ", "héllo"]),
    c(r"\W+",              &["...", "abc", "a.b"]),
    c(r"\s+",              &["   ", "a b", "abc", "\t\n"]),
    c(r"\S+",              &["abc", "   ", "a b"]),

    // ---- ASCII (Unicode-disabled) classes -------------------------------
    cf(r"\w+", false, false, &["héllo", "abc_9", "café"]),
    cf(r"\d+", false, false, &["123", "٤٢", "abc"]),
    cf(r"\s+", false, false, &[" \t", "\u{a0}", "x"]),
    cpf(r"[[:alpha:]]+", false, false, &["abcÆ", "abc", "123"]),
    cf(r"(?-u)\b[A-Z0-9._%+-]+@[A-Z0-9.-]+\.[A-Z]{2,4}\b", false, true,
       &["mail jam.slam@gmail.com here", "no mail here", "a@b.co"]),

    // ---- Unicode properties (general category & scripts) ----------------
    c(r"\p{L}+",           &["café", "12", "Ωmega", "_"]),
    c(r"\p{Lu}+",          &["ABC", "abc", "AbC"]),
    c(r"\P{L}+",           &["123 ", "abc", "a1"]),
    c(r"\p{N}+",           &["123", "abc", "½"]),
    c(r"\pL+",             &["abc", "1"]),
    c(r"\p{Greek}+",       &["αβγ", "abc", "αbγ"]),
    c(r"\p{Script=Latin}+", &["latin", "Ωmega", ""]),

    // ---- anchors & boundaries -------------------------------------------
    c(r"^abc",             &["abc", "xabc", "abcx"]),
    c(r"^abc$",            &["abc", "abcd", "xabc"]),
    c(r"^$",               &["", "a"]),
    c(r"\Aabc\z",          &["abc", "abcd", "xabc"]),
    c(r"\babc\b",          &["abc", "xabcx", " abc ", "abcd"]),
    c(r"\bcat\b",          &["the cat sat", "category", "a cat"]),
    c(r"\Bod\B",           &["modern", "od", "nod"]),
    c(r"\w+\b",            &["hi there", "  ", "one"]),
    c(r"foo$",             &["a foo", "foobar", "foo"]),
    cf(r"(?m)^\w+", true, false, &["one\ntwo\nthree", "  x"]),
    cf(r"(?m)\d+$", true, false, &["a1\nb22\nc333", "x"]),

    // ---- quantifiers: greedy, lazy, bounded ------------------------------
    c(r"a*",               &["", "aaa", "baaa"]),
    c(r"a+",               &["", "aaa", "baaa"]),
    c(r"a?b",              &["b", "ab", "aab"]),
    c(r"a{3}",             &["aa", "aaa", "aaaa"]),
    c(r"a{2,}",            &["a", "aaaa"]),
    c(r"a{2,4}",           &["a", "aa", "aaaaa"]),
    c(r"a{0,2}b",          &["b", "ab", "aab", "aaab"]),
    c(r"<.*>",             &["<a><b>", "<a>", "no tags"]),
    c(r"<.*?>",            &["<a><b>", "<a>", "no tags"]),
    c(r"\d{1,3}",          &["1", "12", "1234"]),
    c(r"colou?r",          &["color", "colour", "colouur"]),
    c(r"a.*b",             &["axxb", "ab", "ba", "a\nb"]),
    cf(r"(?s)a.*b", true, false, &["a\nxx\nb", "ab"]),
    cf(r"a+", true, false, &["aaa"]),                       // greedy baseline
    cf(r"(?U)a+", true, false, &["aaa"]),                   // swap-greed inline
    cf(r"(?U)a+?", true, false, &["aaa"]),

    // ---- alternation (preference order & empties) -----------------------
    c(r"cat|dog|bird",     &["cat", "dog", "bird", "fish", "doghouse"]),
    c(r"a|ab|abc",         &["abc", "ab", "a"]),
    c(r"abc|ab",           &["abc", "ab"]),
    c(r"(foo|foobar)",     &["foobar", "foo"]),
    c(r"|b",               &["abc", "b", ""]),
    c(r"b|",               &["abc", "b"]),
    c(r"(?:)|b",           &["abc"]),

    // `(a|b|)+` is omitted: its final empty-iteration capture span follows .NET
    // semantics and differs from the regex crate; it is pinned in `specs.rs`.

    // ---- groups: capturing, non-capturing, nested -----------------------
    c(r"(ab)+",            &["ababab", "ab", "aba", ""]),
    c(r"(?:ab)+c",         &["ababc", "abc", "ababd"]),
    // Bounded general (multi-char body) loops. `{2,4}` over five reps must cap at
    // four -> span (0,8) (catches an off-by emitting `max+min` unrolled copies);
    // `{2,64}` exercises a bound exactly at the unroll limit (catches rejecting
    // the boundary with `>=`).
    c(r"(?:ab){2,4}",      &["ababababab", "abab", "ab", "ababab"]),
    c(r"(?:ab){2,64}",     &["abab", "ababab", "ab"]),
    // Nested bounded repeats whose achievable totals are NOT contiguous: the
    // outer `{1,2}` over an inner `{2}` reaches 2 or 4 repeats of `ab`, never 3.
    // Merging these to `(?:ab){2,4}` adds strings to the language, so `"ababab"`
    // must match `0..4` rather than `0..6`. Regression for the vacuously-false
    // `too_lumpy` contiguity guard.
    c(r"(?:(?:ab){2}){1,2}", &["ababab", "abab", "abababab", "ab"]),
    // The contiguous sibling, which must still merge: [1,2] and [2,4] overlap.
    c(r"(?:(?:ab){1,2}){1,2}", &["ababab", "abab", "ab"]),
    c(r"(a)(b)(c)",        &["abc", "abx"]),
    c(r"(\w+)=(\w+)",      &["key=val", "k=v=w", "no equals"]),
    c(r"(a(b(c)))",        &["abc", "ab"]),
    c(r"(a)?b",            &["b", "ab"]),
    c(r"(\d{4})-(\d{2})-(\d{2})", &["2024-01-31", "2024-1-1", "x"]),
    c(r"(a*)(a*)",         &["aaa", ""]),
    c(r"(a+)(a+)",         &["aaaa", "a"]),
    // Auto-atomicity rewrites the greedy `(a)+` to an atomic loop, so the whole
    // alternative can fail after group 1 has been written. The oracle reports
    // group 1 as `None` on "aa"; anything else means the loop kept a capture
    // from an abandoned attempt.
    c(r"(?:(a)+b)|a",      &["aa", "aab", "b"]),

    // ---- leading-class prefilter selectivity ----------------------------
    // A negated set is **not** a case pair: it must not be folded into a leading
    // case-insensitive literal (which would wrongly require `a`/`A` at the start).
    c(r"[^aA]bc",          &["xbc", "abc", "Abc", " bc"]),
    // A 3-member set is not an ASCII case pair: folding it to a leading literal
    // would wrongly skip the `b` branch.
    c(r"[aAb]c",           &["bc", "ac", "Ac", "zc"]),

    // ---- empty / zero-width iteration ------------------------------------
    c(r"",                 &["abc", ""]),
    c(r"a*?",              &["aaa", ""]),
    c(r"\b",               &["ab cd", " ", ""]),
    c(r"(?:a|)",           &["aaa", "bbb"]),
    c(r"x*",               &["", "axbxc"]),

    // ---- flags: inline & scoped ------------------------------------------
    cf(r"abc", true, true, &["ABC", "AbC", "abc", "xyz"]),
    c(r"(?i)abc",          &["ABC", "abc", "AbC", "abd"]),
    c(r"(?i)a(?-i)bc",     &["Abc", "ABC", "abc"]),
    c(r"(?i:foo)bar",      &["FOObar", "FOOBAR", "foobar"]),
    // Unicode *simple* case folding is implemented in full; Unicode *full* case
    // folding (`ß` ≡ `ss`), which no engine `regexity` models applies under
    // `(?i)`, is not. Both sides of that line are pinned in `specs.rs`.
    c(r"(?x) a b c  # comment", &["abc", "a b c"]),
    c(r"(?i)[a-z]+",       &["HeLLo", "123"]),
    // A literal range wider than the 0x1000 compile-time expansion limit must
    // still fold. This one is skipped for per-code-point expansion and handed to
    // the runtime closure instead; dropping it silently produced a false
    // negative, since `K` is in the class only via its lowercase `k`.
    // A literal range wider than the 0x1000 compile-time expansion limit must
    // still fold. This range is skipped for per-code-point expansion and handed
    // to the runtime closure instead; dropping it silently produced a false
    // negative. Cherokee is the clean probe: the uppercase block U+13A0.. sits
    // inside the range while its lowercase U+AB70.. sits outside, so a match on
    // the lowercase form is only possible if the folding survived.
    c(r"(?i)[\u13A0-\u23A1]", &["\u{AB70}", "\u{13A0}", "\u{1500}", "z"]),

    // ---- case-insensitive built-in classes -------------------------------
    // `(?i)` must case-fold built-ins (`\p{..}`, POSIX) too, not just literal
    // ranges. Bare and bracketed forms take different parse paths, so both are
    // pinned. The negated forms fold *then* negate: `a` is in the case closure
    // of `\p{Lu}` (its uppercase `A` is `Lu`), so `(?i)\P{Lu}` must not match it.
    c(r"(?i)\p{Lu}",       &["abc", "ABC", "123"]),
    c(r"(?i)\p{Ll}",       &["ABC", "abc", "123"]),
    c(r"(?i)\P{Lu}",       &["a", "A", "1"]),
    c(r"(?i)\P{Ll}",       &["A", "a", "1"]),
    c(r"(?i)[\p{Lu}]",     &["abc", "ABC", "123"]),
    c(r"(?i)[^\p{Lu}]",    &["a", "A", "1"]),
    cp(r"(?i)[[:upper:]]",  &["abc", "ABC", "123"]),
    cp(r"(?i)[[:lower:]]",  &["ABC", "abc", "123"]),
    cp(r"(?i)[[:^upper:]]", &["a", "A", "1"]),
    cp(r"(?i)[[:^lower:]]", &["A", "a", "1"]),
    cp(r"(?i)[^[:upper:]]", &["a", "A", "1"]),
    cp(r"(?i)[[:alpha:]]+", &["AbC", "123"]),
    // Already closed under case mapping, so folding must leave them alone.
    c(r"(?i)\w+",          &["aA_1", " "]),
    c(r"(?i)\d+",          &["123", "abc"]),
    c(r"(?i)\W",           &[" ", "a"]),

    // ---- real-world-ish --------------------------------------------------
    c(r"[-+]?[0-9]*\.?[0-9]+", &["0.1", "-42", "+3.14", "1.", ".5", "abc"]),
    c(r"[a-z0-9._%+-]+@[a-z0-9.-]+\.[a-z]{2,}", &["jam.slam@gmail.com", "a@b", "x"]),
    cf(r"^(?:19|20)\d\d[-/.](?:0[1-9]|1[012])[-/.](?:0[1-9]|[12][0-9]|3[01])$",
       false, false, &["2024-01-31", "1900-13-01", "1999/12/25", "abc"]),
    c(r"#[0-9a-fA-F]{6}",  &["#ff8800", "#GGG000", "#abc"]),
    c(r"\b\w+@\w+\.\w+\b", &["a@b.co x", "no"]),
    c(r"https?://[^\s]+",  &["see http://x.io/a now", "ftp://no"]),
    c(r"(\d+)(?:st|nd|rd|th)", &["1st 2nd 3rd 4th", "5x"]),

    // ---- SIMD loop scans -------------------------------------------------
    // Single-character loops are vectorized with a `RangeScanner`, so the
    // haystacks here must be long enough to run the 32-byte AVX2 chunk loop, the
    // 16-byte SSE2 tail and the scalar remainder, with the run ending at a
    // variety of offsets relative to those boundaries. The short haystacks used
    // elsewhere in this corpus only ever reach the scalar tail.
    //
    // Positive ASCII-only classes: the loop ends at the first NON-member, which
    // is found by inverting the scanner's mask.
    c(r"[a-z]+", &[
        "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz!rest",
        "abcdefghijklmnop!rest",                 // stop exactly at 16
        "abcdefghijklmnopqrstuvwxyzabcdef!rest", // stop exactly at 32
        "abcdefghijklmnopqrstuvwxyzabcde!rest",  // stop at 31
        "abcdefghijklmnopqrstuvwxyzabcdefg!rest",// stop at 33
        "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz", // run to EOF
        // A multi-byte char must end the run, and its offset is a char boundary.
        "abcdefghijklmnopqrstuvwxyzabcdefé",
    ]),
    c(r"[0-9a-fA-F]+", &[
        "0123456789abcdefABCDEF0123456789abcdefZZZ",
        "deadbeefdeadbeefZZZ",
    ]),
    // A single-char loop is a one-range positive class.
    c(r"a+b", &[
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaab",
        "aaaaaaaaaaaaaaaab",
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaab",
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    ]),
    // Negated classes too wide for a `memchr` fall back to a range scan for the
    // first inner member.
    c(r"[^a-e]+", &[
        "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzc",
        "zzzzzzzzzzzzzzzzc",
        "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzc",
        // Non-ASCII continues the run: `é` is not in `[a-e]`.
        "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzéézzzzc",
    ]),
    c(r"[^aeiou0-9]+", &[
        "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzze",
        "bcdfghjklmnpqrstvwxyz5",
    ]),
    // ASCII-mode built-ins are decidable on the high range; the Unicode forms are
    // not, and must keep using the scalar per-char loop.
    cf(r"\w+", false, false, &[
        "abcdefghijklmnopqrstuvwxyz0123456789_ABC!rest",
        "aaaaaaaaaaaaaaaa!rest",
    ]),
    cf(r"\W+", false, false, &[
        "!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!a",
        "!!!!!!!!!!!!!!!!a",
    ]),
    // The Unicode forms stay on the scalar loop, but are kept here so that a
    // future attempt to vectorize them is checked on long haystacks too.
    c(r"\w+", &[
        "abcdefghijklmnopqrstuvwxyz0123456789_ABC!rest",
        "abcdefghijklmnopqrstuvwxyzéééabc!rest",
    ]),
    c(r"\s+", &[
        "                                 x",
        "\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\tx",
    ]),
    c(r"\d+", &[
        "01234567890123456789012345678901234567890x",
        "0123456789012345x",
    ]),
    // Bounded loops take the capped char-walk rather than the raw scan end.
    c(r"[a-z]{3,10}", &[
        "abcdefghijklmnopqrstuvwxyzabcdefghij!rest",
        "ab",
    ]),
    c(r"[^a-e]{2,5}x", &["zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzx", "zzx"]),
];
