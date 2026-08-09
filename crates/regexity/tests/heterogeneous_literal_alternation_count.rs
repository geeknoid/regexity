#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str =
    r"XXX|__|_$|^MBEDTLS_.*CONFIG_FILE$|MBEDTLS_TEST_LIBTESTDRIVER*|PSA_CRYPTO_DRIVER_TEST";

regex!(
    HeterogeneousLiterals,
    r"XXX|__|_$|^MBEDTLS_.*CONFIG_FILE$|MBEDTLS_TEST_LIBTESTDRIVER*|PSA_CRYPTO_DRIVER_TEST",
    dialect = Go
);

#[test]
fn heterogeneous_literal_counts_match_reference() {
    let reference = regex::Regex::new(PATTERN).unwrap();
    let dense_misses = "XX_MBEdTLS_TEST_LIBTESTDRIVS".repeat(16 * 1024);
    for haystack in [
        "",
        "XXX",
        "__",
        "_",
        "___",
        "XXX__XXX",
        "prefix XXX middle __ suffix_",
        "MBEDTLS_CONFIG_FILE",
        "MBEDTLS_anything_CONFIG_FILE",
        "MBEDTLS_anything_CONFIG_FILE\n",
        "before MBEDTLS_anything_CONFIG_FILE",
        "MBEDTLS_line\nCONFIG_FILE",
        "MBEDTLS_TEST_LIBTESTDRIVE",
        "MBEDTLS_TEST_LIBTESTDRIVER",
        "MBEDTLS_TEST_LIBTESTDRIVERRRR tail",
        "PSA_CRYPTO_DRIVER_TEST",
        "PSA_CRYPTO_DRIVER_TESTPSA_CRYPTO_DRIVER_TEST",
        dense_misses.as_str(),
    ] {
        assert_eq!(
            HeterogeneousLiterals.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}

#[test]
fn heterogeneous_literal_find_preserves_priority_and_span() {
    assert_eq!(
        HeterogeneousLiterals
            .find("___")
            .map(|matched| matched.as_str()),
        Some("__")
    );
    assert_eq!(
        HeterogeneousLiterals
            .find("MBEDTLS_TEST_LIBTESTDRIVERRR!")
            .map(|matched| matched.as_str()),
        Some("MBEDTLS_TEST_LIBTESTDRIVERRR")
    );
}
