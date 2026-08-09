#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r"VPCMP(EQ|GT|U)?[BWDQ]|VCMPP[SD]";

regex!(
    PrefixSuffixClasses,
    r"VPCMP(EQ|GT|U)?[BWDQ]|VCMPP[SD]",
    dialect = Go
);
regex!(PrefixAmbiguity, r"AB(?:C)?[XY]|ABC[ZW]", dialect = Go);

#[test]
fn prefix_suffix_class_counts_match_reference() {
    let reference = regex::Regex::new(PATTERN).unwrap();
    let mut valid = Vec::new();
    for suffix in ["", "EQ", "GT", "U"] {
        for final_char in ['B', 'W', 'D', 'Q'] {
            valid.push(format!("VPCMP{suffix}{final_char}"));
        }
    }
    valid.extend(["VCMPPS".to_string(), "VCMPPD".to_string()]);
    for haystack in &valid {
        assert_eq!(PrefixSuffixClasses.count(haystack), 1, "{haystack:?}");
    }

    let adjacent = valid.join("");
    assert_eq!(
        PrefixSuffixClasses.count(&adjacent),
        reference.find_iter(&adjacent).count()
    );
    let dense_misses = "VPCMPVPCMPVPCMP".repeat(16 * 1024);
    for haystack in [
        "",
        "VPCMP",
        "VPCMPEQ",
        "VPCMPEQX",
        "VPCMPGTS",
        "VCMPPB",
        "VPCMPXVPCMPXVPCMPX",
        dense_misses.as_str(),
    ] {
        assert_eq!(
            PrefixSuffixClasses.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}

#[test]
fn prefix_ambiguity_and_capture_apis_preserve_priority() {
    assert_eq!(PrefixAmbiguity.find("ABCZ").unwrap().as_str(), "ABCZ");
    assert_eq!(PrefixAmbiguity.count("ABCXABCZABY"), 3);

    let captures = PrefixSuffixClasses.captures("VPCMPGTW").unwrap();
    assert_eq!(captures.get(0).unwrap().as_str(), "VPCMPGTW");
    assert_eq!(captures.get(1).unwrap().as_str(), "GT");
}
