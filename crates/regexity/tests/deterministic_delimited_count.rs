#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r"(?i)/\*![0-9]* *DEFINER *= *[^*]*\*/|DEFINER *= *`[^`]*`@`[^`]*`";

regex!(
    Definers,
    r"(?i)/\*![0-9]* *DEFINER *= *[^*]*\*/|DEFINER *= *`[^`]*`@`[^`]*`",
    dialect = Python
);

fn assert_parity(haystack: &str) {
    let reference = regex::RegexBuilder::new(PATTERN)
        .case_insensitive(true)
        .build()
        .unwrap();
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
