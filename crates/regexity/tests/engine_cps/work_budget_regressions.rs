#![allow(missing_docs, reason = "test code")]

use std::panic;

use regexity::{Regex, regex};

regex!(
    Expression1170,
    r####"(?<!\/\/.*)(?<=^|;|\*\/)\s*import(?!\s+type)(?:[\w*{}\n\r\t, ]+from)?\s*("[^"]+"|'[^']+')\s*(?=$|;|\/\/|\/\*)"####,
    dialect = JavaScript
);
fn count_1170(haystack: &str) -> usize {
    Expression1170.count(haystack)
}

regex!(
    Expression1286,
    r####"(?<=^|[\s(])starts with(?=[\s(])|(?<=^|[\s(])ends with(?=[\s(])|(?<=^|[\s(])contains(?=[\s(])|(?<=^|[\s(])matches(?=[\s(])|(?<=^|[\s(])not in(?=[\s(])|(?<=^|[\s(])not(?=[\s(])|(?<=^|[\s(])xor(?=[\s(])|(?<=^|[\s(])and(?=[\s(])|\=\=\=|\!\=\=|(?<=^|[\s(])or(?=[\s(])|\|\||&&|\=\=|\!\=|\>\=|\<\=|(?<=^|[\s(])in(?=[\s(])|\.\.|\*\*|\<\<|\>\>|\!|\||\^|&|\<|\>|\+|\-|~|\*|\/|%"####,
    dialect = Pcre
);
fn count_1286(haystack: &str) -> usize {
    Expression1286.count(haystack)
}

regex!(
    Expression1781,
    r####"(?xi)
# ---------- boundaries ----------
(?<!\w)                          # not after a letter/digit/underscore
(?<![A-Za-z0-9]-)                # avoid starting inside hyphenated tokens (GUID middles, etc.)

# ---------- global do-not-match guards ----------
(?!                              # ISO date (yyyy-mm-dd / yyyy.mm.dd / yyyy/mm/dd)
   (?:19|20)\d{2}[-./](?:0[1-9]|1[0-2])[-./](?:0[1-9]|[12]\d|3[01])\b
)
(?!                              # EU date (dd-mm-yyyy / dd.mm.yyyy / dd/mm/yyyy)
   (?:0[1-9]|[12]\d|3[01])[-./](?:0[1-9]|1[0-2])[-./](?:19|20)\d{2}\b
)
(?!                              # ISO datetime like 2025-08-24T14:32[:ss][Z|±hh:mm]
   (?:19|20)\d{2}-\d{2}-\d{2}[T\s]\d{2}:\d{2}(?::\d{2})?(?:Z|[+-]\d{2}:\d{2})?\b
)
(?!\b(?:\d{1,3}\.){3}\d{1,3}(?::\d{1,5})?\b)   # IPv4 with optional :port
(?!\b[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}\b)  # GUID, lowercase
(?!\b[0-9A-F]{8}-(?:[0-9A-F]{4}-){3}[0-9A-F]{12}\b)  # GUID, uppercase
(?!\bv?\d+(?:\.\d+){2,}\b)       # semantic/file versions like 1.2.3 or 10.0.22631.3448
(?!\b(?:[0-9A-F]{2}[:-]){5}[0-9A-F]{2}\b)       # MAC address

# ---------- digit budget ----------
(?=(?:[^\r\n]*\d){7,15}[^\r\n]*(?:\r\n|$))
(?=(?:\D*\d){7,15})              # 7–15 digits in total

# ---------- number body ----------
(?:
# A with explicit country code, allow compact digits (E.164-ish) or grouped
  (?:\+|00)[1-9]\d{0,2}
  (?:
    [\p{Zs}.\-\/]*\d{6,14}
    |
    [\p{Zs}.\-\/]* (?:\(\d{1,4}\)|\d{1,4})
    (?:[\p{Zs}.\-\/]+(?:\(\d{2,4}\)|\d{2,4})){1,6}
  )
  |
      # B no country code => require separators between blocks (avoid plain big ints)
  (?:\(\d{1,4}\)|\d{1,4})
  (?:[\p{Zs}.\-\/]+(?:\(\d{2,4}\)|\d{2,4})){1,6}
)

# ---------- optional extension ----------
(?:[\p{Zs}.\-,:;]* (?:ext\.?|x) [\p{Zs}]* (?<ext>\d{1,6}))?

# ---------- end boundary (allow whitespace/newlines at edges) ----------
(?!-\w)                          # don't end just before '-letter'/'-digit'
(?!\w)                           # don't be immediately followed by a word char"####,
    dialect = DotNet
);
fn count_1781(haystack: &str) -> usize {
    Expression1781.count(haystack)
}

regex!(
    Expression2838,
    r####"(\s+|(?<=\s)(?::[a-z-]+:)?`\S+|[^\s\w]*\w+[a-zA-Z]-(?=\w+[a-zA-Z])|(?<=[\w\!\"\'\&\.\,\?])-{2,}(?=\w))"####,
    dialect = Python
);
fn count_2838(haystack: &str) -> usize {
    Expression2838.count(haystack)
}

regex!(
    Expression3425,
    r####".*(.+(?<!\s)\.(?:[a-zA-Z_]\w*)?)$"####,
    dialect = Python
);
fn count_3425(haystack: &str) -> usize {
    Expression3425.count(haystack)
}

regex!(
    Expression3428,
    r####".*(?=\s(?:[Ee]\d+|\d+)$)"####,
    dialect = DotNet
);
fn count_3428(haystack: &str) -> usize {
    Expression3428.count(haystack)
}

regex!(
    Expression7286,
    r####"\G(\s*(;\s*)*(?<stylename>[^:]+?)\s*:\s*(?<styleval>[^;]*))*\s*(;\s*)*$"####,
    dialect = DotNet
);
fn count_7286(haystack: &str) -> usize {
    Expression7286.count(haystack)
}

regex!(
    Expression8151,
    r####"\s(?=(?:[^"]|"[^"]*")*$)"####,
    dialect = Pcre
);
fn count_8151(haystack: &str) -> usize {
    Expression8151.count(haystack)
}

regex!(
    Expression8199,
    r####"\s*(@\(@\s*(?!/)\s*(?P<array>.*?)\s*@\)@\s*\*\s*(?P<len>.*?)|(\*\s*(?P<len2>.*?)|)\s*(@\(@\s*(?!/)\s*(?P<array2>.*?)\s*@\)@|))\s*(=\s*(?P<init>.*?)|(@\(@|)/\s*(?P<init2>.*?)\s*/(@\)@|)|)\s*\Z"####,
    dialect = Python
);
fn count_8199(haystack: &str) -> usize {
    Expression8199.count(haystack)
}

regex!(
    Expression8749,
    r####"^(%|ceil\s*\(|floor\s*\(|exp\s*\(|max\s*\(|min\s*\(|abs\s*\(|log(?:2|10)?\s*\(|logn\s*\(|ln\s*\(|sqrt\s*\(|pow\s*\(|root\s*\(|factorial\s*\(|si?gn\s*\(|round\s*\(|rand\s*\(\)|randi\s*\((?=[^\)])|sin\s*\(|cos\s*\(|tan\s*\(|arcsin\s*\(|arccos\s*\(|arctan\s*\(|cot\s*\(|sec\s*\(|csc\s*\(|arccot\s*\(|arcsec\s*\(|arccsc\s*\(|sinh\s*\(|cosh\s*\(|tanh\s*\(|arsinh\s*\(|arcosh\s*\(|artanh\s*\(|coth\s*\(|sech\s*\(|csch\s*\(|arcoth\s*\(|arsech\s*\(|arcsch\s*\(|rad\s*\(|deg\s*\(|grad\s*\(|pi|==|~=|&&|\|\||((\d+(?:\.\d*)?|\.\d+)[eE](-?\d+))|e|[0-9]|0[xX][0-9a-fA-F]+|0[bB][01]+|0[oO][0-7]+|[\+\-\*\/\^\., "]|[\(\)\|\!\[\]])+$"####,
    dialect = DotNet
);
fn count_8749(haystack: &str) -> usize {
    Expression8749.count(haystack)
}

regex!(
    Expression8845,
    r####"^(.*)-(.*-\d+\w*) \2$"####,
    dialect = Pcre
);
fn count_8845(haystack: &str) -> usize {
    Expression8845.count(haystack)
}

regex!(
    Expression9203,
    r####"^(?:\[(?<subgroup>.+?)\][-_. ]?)?(?<title>.+?)(?:(?:[-_\W](?<![()\[!]))+(?<absoluteepisode>(?<!\d+)\d{2,3}(\.\d{1,2})?(?!\d+|[ip])))+.*?(?<hash>[(\[]\w{8}[)\]])?$"####,
    dialect = DotNet
);
fn count_9203(haystack: &str) -> usize {
    Expression9203.count(haystack)
}

regex!(
    Expression9417,
    r####"^(?<title>.+?)?(?:(?:[-_. ](?<![()\[!]))*(?<!\d{1,2}-)(?<season>(?<!\d+|\(|\[|e|x)\d{2})(?<episode>(?<!e|x)(?:[1-9][0-9]|[0][1-9])(?!p|i|\d+|\)|\]|\W\d+|\W(?:e|ep|x)\d+)))+([-_. ]+|$)(?!\\)"####,
    dialect = DotNet
);
fn count_9417(haystack: &str) -> usize {
    Expression9417.count(haystack)
}

regex!(
    Expression14007,
    r####"(\w+)(?=baz)"####,
    dialect = JavaScript
);
fn count_14007(haystack: &str) -> usize {
    Expression14007.count(haystack)
}

fn longest_literal(expression: &str) -> String {
    expression
        .split(|character: char| !character.is_ascii_alphanumeric())
        .max_by_key(|literal| literal.len())
        .filter(|literal| literal.len() >= 2)
        .unwrap_or("match")
        .chars()
        .take(64)
        .collect()
}

fn witness_haystack(expression: &str, regime: &str) -> String {
    match regime {
        "ascii-prose" => {
            "The quick brown fox jumps over 13 lazy dogs. status=200 path=/api/v1/users\n"
                .repeat(256)
        }
        "a-run-4096" => "a".repeat(4096),
        "a-run-65536" => "a".repeat(65_536),
        "zero-run" => "0".repeat(8192),
        "space-run" => " ".repeat(8192),
        "alternating" => "ab01_- ".repeat(4096),
        "literal-sparse" => {
            let literal = longest_literal(expression);
            format!("{}{}{}", "x".repeat(4096), literal, "y".repeat(4096))
        }
        _ => unreachable!(),
    }
}

#[expect(
    clippy::type_complexity,
    reason = "the test matrix records optional match spans and their capture or callback data explicitly"
)]
#[test]
fn all_corpus_work_budget_witnesses_complete_without_panicking() {
    let cases: &[(usize, &str, &str, usize, fn(&str) -> usize)] = &[
        (
            1170,
            Expression1170.as_str(),
            "literal-sparse",
            0,
            count_1170,
        ),
        (1286, Expression1286.as_str(), "a-run-65536", 0, count_1286),
        (1781, Expression1781.as_str(), "alternating", 0, count_1781),
        (2838, Expression2838.as_str(), "a-run-4096", 0, count_2838),
        (3425, Expression3425.as_str(), "ascii-prose", 0, count_3425),
        (3428, Expression3428.as_str(), "ascii-prose", 0, count_3428),
        (7286, Expression7286.as_str(), "space-run", 1, count_7286),
        (
            8151,
            Expression8151.as_str(),
            "ascii-prose",
            2816,
            count_8151,
        ),
        (8199, Expression8199.as_str(), "a-run-65536", 1, count_8199),
        (8749, Expression8749.as_str(), "zero-run", 1, count_8749),
        (8845, Expression8845.as_str(), "alternating", 0, count_8845),
        (9203, Expression9203.as_str(), "space-run", 0, count_9203),
        (9417, Expression9417.as_str(), "space-run", 0, count_9417),
        (
            14007,
            Expression14007.as_str(),
            "literal-sparse",
            1,
            count_14007,
        ),
    ];

    for &(index, expression, regime, expected, count) in cases {
        let haystack = witness_haystack(expression, regime);
        let result = panic::catch_unwind(|| count(&haystack));
        assert!(result.is_ok(), "corpus index {index} panicked in {regime}");
        assert_eq!(
            result.ok(),
            Some(expected),
            "corpus index {index} returned the wrong count in {regime}"
        );
    }
}

#[test]
fn exhaustion_fallback_covers_the_public_search_surface() {
    let haystack = "a".repeat(65_536);
    assert!(!Expression1286.is_match(&haystack));
    assert!(!Expression1286.is_match_at(&haystack, 0));
    assert!(Expression1286.find(&haystack).is_none());
    assert!(Expression1286.find_at(&haystack, 0).is_none());
    assert_eq!(Expression1286.find_iter(&haystack).count(), 0);
    assert!(Expression1286.captures(&haystack).is_none());
    assert!(Expression1286.captures_at(&haystack, 0).is_none());
    assert_eq!(Expression1286.captures_iter(&haystack).count(), 0);

    let mut locations = Expression1286.capture_locations();
    assert!(
        Expression1286
            .captures_read(&mut locations, &haystack)
            .is_none()
    );
    assert!(
        Expression1286
            .captures_read_at(&mut locations, &haystack, 0)
            .is_none()
    );
    assert_eq!(Expression1286.count(&haystack), 0);
    assert_eq!(Expression1286.replace(&haystack, "x"), haystack);
    assert_eq!(Expression1286.replace_all(&haystack, "x"), haystack);
    assert_eq!(Expression1286.replacen(&haystack, 2, "x"), haystack);
    assert_eq!(
        Expression1286.split(&haystack).collect::<Vec<_>>(),
        [&haystack]
    );
    assert_eq!(
        Expression1286.splitn(&haystack, 2).collect::<Vec<_>>(),
        [&haystack]
    );
}

#[test]
fn optional_title_with_nested_runs_preserves_backtracking_and_captures() {
    for title in ["", "show", "\u{e9}pisode", "0101p "] {
        let text = format!("{title} 0102 ");
        let captures = Expression9417.captures(&text).expect("season and episode");
        assert_eq!(
            captures
                .get(0)
                .expect("test fixture must compile or produce the expected match")
                .as_str(),
            text
        );
        assert_eq!(
            captures
                .name("season")
                .expect("test fixture must compile or produce the expected match")
                .as_str(),
            "01"
        );
        assert_eq!(
            captures
                .name("episode")
                .expect("test fixture must compile or produce the expected match")
                .as_str(),
            "02"
        );
        assert_eq!(Expression9417.count(&text), 1);
        assert_eq!(
            Expression9417.find_iter(&text).count(),
            Expression9417.count(&text)
        );
    }
    for suffix in ["0101p", "0101i", "0000 ", "0102\\"] {
        let text = format!("{}{suffix}", " ".repeat(16_384));
        assert_eq!(Expression9417.count(&text), 0, "{suffix}");
        assert!(!Expression9417.is_match(&text), "{suffix}");
        assert!(Expression9417.captures(&text).is_none(), "{suffix}");
    }
    let text = format!("{}0102 ", " ".repeat(16_384));
    let captures = Expression9417.captures(&text).expect("long valid prefix");
    assert_eq!(
        captures
            .name("season")
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "01"
    );
    assert_eq!(
        captures
            .name("episode")
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "02"
    );
}

#[test]
fn cached_atomic_runs_respect_iteration_boundaries_and_capture_rollback() {
    regex!(
        AtomicPairs,
        r"^(.*?)(?:ab)*+(X|XX)+$",
        dialect = Pcre,
        force_backend = Cps
    );
    let reference = regex::Regex::new(r"^(.*?)(?:ab)*(X|XX)+$")
        .expect("test fixture must compile or produce the expected match");
    for prefix in ["", "a", "ba", "\u{e9}", "ababa"] {
        for suffix in ["X", "XX", "XXX", "XY", "XabX", "XabY"] {
            let text = format!("{prefix}{}{suffix}", "ab".repeat(33));
            let expected = reference.captures(&text).map(|captures| {
                captures
                    .iter()
                    .map(|capture| capture.map(|matched| matched.range()))
                    .collect::<Vec<_>>()
            });
            let actual = AtomicPairs.captures(&text).map(|captures| {
                captures
                    .iter()
                    .map(|capture| capture.map(|matched| matched.start()..matched.end()))
                    .collect::<Vec<_>>()
            });
            assert_eq!(actual, expected, "{text}");
            assert_eq!(AtomicPairs.count(&text), usize::from(expected.is_some()));
        }
    }
}
