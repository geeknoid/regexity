#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r"(?i)/\*![0-9]* *DEFINER *= *[^*]*\*/|DEFINER *= *`[^`]*`@`[^`]*`";

regex!(
    Definers,
    r"(?i)/\*![0-9]* *DEFINER *= *[^*]*\*/|DEFINER *= *`[^`]*`@`[^`]*`",
    dialect = Python
);

regex!(
    MixedQuotes,
    r#""[^"']*'[^"]*"|'[^'"]*"[^']*'"#,
    dialect = Rust
);
regex!(EitherQuotes, r#""[^"]+"|'[^']+'"#, dialect = Rust);
regex!(TicksAndTildes, r"`[^`]+`|~[^~]*~", dialect = Rust);
regex!(ThreeStops, r"`[^`~\n]+`|~[^~`\n]*~", dialect = Rust);
regex!(ThreeOpeners, r"`[^`]+`|~[^~]*~|![^!]*!", dialect = Rust);
regex!(MultiScalarFallback, r"~[^~]{2,}~|`[^`]+`", dialect = Rust);
regex!(UnicodeClassFallback, r"`[^`\pL]*`|~[^~]*~", dialect = Rust);
regex!(SharedOpenerFallback, r"`[^`x]*x|`[^`y]*y", dialect = Rust);

fn byte_opener_parity(samples: &[String]) {
    fn check(matcher: &impl Regex<str>, samples: &[String]) {
        let reference = regex::Regex::new(matcher.as_str())
            .expect("test fixture must compile or produce the expected match");
        for text in samples {
            assert_eq!(
                matcher.count(text),
                reference.find_iter(text).count(),
                "{}: {text:?}",
                matcher.as_str()
            );
        }
    }
    check(&MixedQuotes, samples);
    check(&EitherQuotes, samples);
    check(&TicksAndTildes, samples);
    check(&ThreeStops, samples);
    check(&ThreeOpeners, samples);
    check(&MultiScalarFallback, samples);
    check(&UnicodeClassFallback, samples);
    check(&SharedOpenerFallback, samples);
}

#[test]
fn byte_opener_fields_preserve_order_and_unicode() {
    let pieces = [
        "\"", "'", "`", "~", "!", "x", "y", "xy", "λ", "é", "😀", "\n", " ", "",
    ];
    let mut samples = Vec::new();
    for first in pieces {
        for second in pieces {
            for third in pieces {
                for fourth in pieces {
                    samples.push(format!("{first}{second}{third}{fourth}"));
                }
            }
        }
    }
    byte_opener_parity(&samples);
}

#[test]
fn byte_opener_fields_preserve_boundaries_and_incomplete_fields() {
    let mut samples = Vec::new();
    for length in [
        0, 1, 2, 15, 16, 31, 32, 63, 64, 127, 128, 255, 256, 257, 4096,
    ] {
        samples.extend([
            format!("{}\"x'y\"'x\"y'`λ`~é~!λ!", "z".repeat(length)),
            format!("\"{}'{}\"", "λ".repeat(length), "é".repeat(length)),
            format!("{}'x\"y'", "\"".repeat(length)),
            format!("{}\"x'y\"", "'".repeat(length)),
            format!("{}'unterminated", "`λ`~λ~".repeat(length)),
            "\"'".repeat(length),
            format!("`{}x", "z".repeat(length)),
            format!("`{}y", "z".repeat(length)),
            format!("`{}~a~", "λ".repeat(length)),
            format!("~{}`a`", "z".repeat(length)),
            format!(
                "{}\0\u{1}#(\"x#'\u{1}y\"'x(\"y'",
                "#(\0\u{1}".repeat(length)
            ),
            format!("{}\"x'y\"`a`~b~!c!", "z".repeat(length).repeat(8)),
        ]);
    }
    byte_opener_parity(&samples);
}

fn assert_parity(haystack: &str) {
    let reference = regex::RegexBuilder::new(PATTERN)
        .case_insensitive(true)
        .build()
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        Definers.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        Definers
            .find_iter(haystack)
            .map(|matched| matched.as_str())
            .collect::<Vec<_>>(),
        reference
            .find_iter(haystack)
            .map(|matched| matched.as_str())
            .collect::<Vec<_>>(),
        "{haystack:?}"
    );
}

#[test]
fn deterministic_definer_fields_preserve_case_and_greediness() {
    for haystack in [
        "",
        "/*!500 DEFINER = root*/",
        "/*! DEFINER=someone@host */",
        "definer = `root`@`localhost`",
        "DeFiNeR   =   `a`@`b`",
        "/*!12 dEfInEr = value*/DEFINER=`x`@`y`",
        "/*!12 DEFINER = unterminated",
        "DEFINER = `missing`@`tail",
        "prefixDEFINER=`x`@`y`suffix",
        "/*!１２ DEFINER = unicode digits are not ASCII*/",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn dense_and_unterminated_definer_openers_remain_correct() {
    for haystack in [
        format!(
            "{}DEFINER=`ok`@`host`",
            "/*!1 DEFINER = unfinished ".repeat(8_192)
        ),
        format!("{}/*!2 DEFINER = ok*/", "DEFINER=`x`@".repeat(16_384)),
        format!("{}tail", "/*!0 DEFINER = no-close ".repeat(16_384)),
        format!("{}tail", "DEFINER=`no-close".repeat(16_384)),
    ] {
        assert_parity(&haystack);
    }
}
