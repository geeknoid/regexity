/// Haystacks applied to *every* parity pattern in addition to its own, for
/// breadth. Free of trailing line terminators (those interact with the `$`/`\Z`
/// divergence, which is pinned in the explicit tests).
pub static POOL: &[&str] = &[
    "",
    "a",
    "ab",
    "abc",
    "12 ab",
    "!!",
    "abcabc",
    "aaa",
    "xabcx",
    "ABC",
    "a.c",
    "a b c",
    "  spaced  ",
    "123",
    "00",
    "3.14",
    "x0FxFF",
    "foo bar baz",
    "café",
    "naïve façade",
    "Ω≈ç√",
    "snake_case_99",
    "tab\tsep",
    "mid\nline",
];
