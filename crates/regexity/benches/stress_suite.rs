// Ten Rust-dialect patterns selected to challenge Regexity's generated
// backtracking architecture. Kept separate from `stress.rs` so tests and
// instruction-count tooling can reuse the exact registry later.

use std::sync::OnceLock;

use regexity::{Regex, regex};

pub struct StressCase {
    pub name: &'static str,
    pub pattern: &'static str,
    pub about: &'static str,
    pub haystack: fn() -> &'static str,
    pub regexity: fn(&str) -> usize,
}

pub fn run_reference(reference: &regex::Regex, haystack: &str) -> usize {
    reference.find_iter(haystack).count()
}

fn repeat_to(seed: &str, bytes: usize) -> String {
    let mut text = String::with_capacity(bytes + seed.len());
    while text.len() < bytes {
        text.push_str(seed);
    }
    text
}

fn cyrillic_words() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| "достопримечательностьX".to_owned())
}

fn lazy_near_misses() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| repeat_to("lowercase-1234567 lowercase-7654321\n", 1024))
}

fn ambiguous_runs() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaac".to_owned())
}

fn credential_near_misses() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| {
        repeat_to(
            "prefix AKIA0123456789ABCDE! ghp_0123456789abcdefghijklmnopqrstuvw! \
             xoxb-1234567890-1234567890-abcdefghijklmnopqrstuvw! ",
            16 * 1024,
        )
    })
}

fn nullable_runs() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| "aaaaaaaaaaaaaaaac".to_owned())
}

fn unicode_pairs() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| repeat_to("Ж1Д2Ю3Я4Ф5Ц6Ч7Ш8X ", 32 * 1024))
}

fn nested_ascii_run() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| {
        let mut text = "a".repeat(16);
        text.push('!');
        text
    })
}

fn ordered_overlap_runs() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| repeat_to("aaaaaaaaaaaaaaaaac", 256))
}

fn optional_chain_runs() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaac".to_owned())
}

macro_rules! stress_cases {
    ($($ty:ident, $name:literal, $pattern:literal, $haystack:ident, $about:literal;)*) => {
        $(#[cfg(any(not(icount_isolate), icount_case = $name))]
        regex!($ty, $pattern);)*

        pub static CASES: &[StressCase] = &[
            $(#[cfg(any(not(icount_isolate), icount_case = $name))]
            StressCase {
                name: $name,
                pattern: $pattern,
                about: $about,
                haystack: $haystack,
                regexity: |text| $ty.count(text),
            }),*
        ];
    };
}

stress_cases! {
    UnicodeNestedRepeat,
    "nested-unicode-repeat",
    r"(?:\p{L}{1,8}){4}X",
    cyrillic_words,
    "ambiguous partitions of a decoded Unicode letter run";

    DenseLazySuffix,
    "dense-lazy-suffix",
    r"(?s:.*?)[A-Z][0-9]{8}",
    lazy_near_misses,
    "a nullable dense prefix with no selective literal prefilter";

    AmbiguousBoundedRepeat,
    "ambiguous-bounded-repeat",
    r"(?:a|aa){16,32}b",
    ambiguous_runs,
    "many equivalent decompositions of a failed bounded repetition";

    CredentialAlternation,
    "credential-alternation",
    r"(?:^|[^A-Za-z0-9])(?:AKIA[A-Z0-9]{16}|ASIA[A-Z0-9]{16}|ghp_[A-Za-z0-9]{36}|github_pat_[A-Za-z0-9_]{40,60}|xoxb-[0-9]{10,13}-[0-9]{10,13}-[A-Za-z0-9]{24}|AIza[0-9A-Za-z_-]{35}|sk_live_[0-9A-Za-z]{24}|SG\.[A-Za-z0-9_-]{22}\.[A-Za-z0-9_-]{43})",
    credential_near_misses,
    "Nosey-Parker-style branches behind a broad context prefix";

    NestedNullableRepeat,
    "nested-nullable-repeat",
    r"(?:a*){8}b",
    nullable_runs,
    "nested repetitions whose body can match empty at every level";

    AlternatingUnicodeClasses,
    "alternating-unicode-classes",
    r"(?:\p{L}\p{N}){8}X",
    unicode_pairs,
    "successful general repeats that decode two Unicode categories per iteration";

    NestedAsciiRepeat,
    "nested-ascii-repeat",
    r"(?:[a-z]{1,8}){8}[A-Z]",
    nested_ascii_run,
    "ambiguous partitions of a dense ASCII run with no literal prefilter";

    OrderedOverlappingAlternation,
    "ordered-overlapping-alternation",
    r"(aaaaaaaaaaaaaaaa|aaaaaaaaaaaaaaa|aaaaaaaaaaaaaa|aaaaaaaaaaaaa|aaaaaaaaaaaa|aaaaaaaaaaa|aaaaaaaaaa|aaaaaaaaa|aaaaaaaa|aaaaaaa|aaaaaa|aaaaa)b",
    ordered_overlap_runs,
    "ordered same-prefix branches that repeatedly fail after different lengths";

    OptionalChainFailure,
    "optional-chain-failure",
    r"a?a?a?a?a?a?a?a?a?a?a?a?a?a?a?a{16}b",
    optional_chain_runs,
    "a classic optional-chain failure with exponentially many naive paths";
}
