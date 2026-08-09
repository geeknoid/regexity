#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str =
    r"XXX|__|_$|^MBEDTLS_.*CONFIG_FILE$|MBEDTLS_TEST_LIBTESTDRIVER*|PSA_CRYPTO_DRIVER_TEST";

#[test]
fn optional_disjoint_affixes_preserve_count_spans_and_captures() {
    regex!(
        OptionalLeading,
        r"-?(?:alpine|willow|maple)",
        dialect = Rust
    );
    regex!(
        OptionalTrailing,
        r"(?:alpine|willow|maple)-?",
        dialect = Rust
    );
    regex!(OptionalBoth, r"-?(spruce|fir)-?", dialect = Rust);
    regex!(Overlapping, r"-?(scat|cat)", dialect = Rust);
    regex!(Interior, r"-?(a-b|c-d)", dialect = Rust);
    fn check(ours: &impl Regex<str>, text: &str) {
        let reference = regex::Regex::new(ours.as_str()).expect("reference compiles");
        let expected = reference
            .find_iter(text)
            .map(|m| m.range())
            .collect::<Vec<_>>();
        assert_eq!(
            ours.count(text),
            expected.len(),
            "{}/{text:?}",
            ours.as_str()
        );
        assert_eq!(
            ours.count_span_bytes(text),
            expected
                .iter()
                .map(std::iter::ExactSizeIterator::len)
                .sum::<usize>(),
            "{}/{text:?}",
            ours.as_str()
        );
        assert_eq!(
            ours.find_iter(text).map(|m| m.range()).collect::<Vec<_>>(),
            expected
        );
        assert_eq!(
            ours.captures_iter(text)
                .map(|caps| caps
                    .iter()
                    .map(|m| m.map(|m| m.range()))
                    .collect::<Vec<_>>())
                .collect::<Vec<_>>(),
            reference
                .captures_iter(text)
                .map(|caps| caps
                    .iter()
                    .map(|m| m.map(|m| m.range()))
                    .collect::<Vec<_>>())
                .collect::<Vec<_>>()
        );
    }
    for length in [0, 1, 2, 15, 16, 63, 64, 255, 256, 257, 1024] {
        for part in ["-", "alpine", "spruce", "fir", "é", "😀", "x"] {
            let text = format!(
                "{}alpine-willow--maple-spruce-fir--sprucefir-scat-cat-a-b-c-d-",
                part.repeat(length)
            );
            check(&OptionalLeading, &text);
            check(&OptionalTrailing, &text);
            check(&OptionalBoth, &text);
            check(&Overlapping, &text);
            check(&Interior, &text);
        }
    }
}

regex!(
    HeterogeneousLiterals,
    r"XXX|__|_$|^MBEDTLS_.*CONFIG_FILE$|MBEDTLS_TEST_LIBTESTDRIVER*|PSA_CRYPTO_DRIVER_TEST",
    dialect = Go
);

#[test]
fn mixed_anchor_literal_guards_preserve_branch_context_and_counts() {
    regex!(IfGuard, r"^if | if ", dialect = Rust);
    regex!(GoGuard, r"^go | go ", dialect = Rust);
    regex!(ReversedIfGuard, r" if |^if ", dialect = Rust);
    for (pattern, count) in [
        (
            r"^if | if ",
            (|text| IfGuard.count(text)) as fn(&str) -> usize,
        ),
        (
            r"^go | go ",
            (|text| GoGuard.count(text)) as fn(&str) -> usize,
        ),
        (
            r" if |^if ",
            (|text| ReversedIfGuard.count(text)) as fn(&str) -> usize,
        ),
    ] {
        let reference = regex::Regex::new(pattern).expect("reference compiles");
        for text in [
            "",
            "if ",
            " if ",
            "ifif ",
            "xif ",
            "go ",
            " go ",
            "if go if ",
            "go go ",
        ] {
            assert_eq!(count(text), reference.find_iter(text).count(), "{text:?}");
        }
        for prefix in ["", "x", "é", "界"] {
            for offset in [0, 1, 31, 32, 63, 64, 255, 256, 257] {
                let text = format!("{prefix}{}if if  if \ngo go  go ", "x".repeat(offset));
                assert_eq!(
                    count(&text),
                    reference.find_iter(&text).count(),
                    "{pattern:?} {text:?}",
                );
            }
        }
    }
}

#[test]
fn literal_class_line_tails_preserve_scalar_and_overlap_boundaries() {
    const PATTERN: &str = r"(read|has)\p{Lu}.*";
    regex!(ClassLines, r"(read|has)\p{Lu}.*");
    regex!(ClassText, r"(?s)(read|has)\p{Lu}.*");
    regex!(InteriorPrefix, r"(alpha|lp)[a-z].*");
    regex!(NewlineClass, r"(alpha|beta)[\nA-Z].*");
    let lines = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    let text = regex::Regex::new(&format!("(?s){PATTERN}"))
        .expect("test fixture must compile or produce the expected match");
    let interior = regex::Regex::new(r"(alpha|lp)[a-z].*")
        .expect("test fixture must compile or produce the expected match");
    let newline = regex::Regex::new(r"(alpha|beta)[\nA-Z].*")
        .expect("test fixture must compile or produce the expected match");
    let misses = "readlower haslower ".repeat(512);
    for haystack in [
        String::new(),
        PATTERN.into(),
        "read".into(),
        "xreadName readOther".into(),
        "xhasÄpfel\nxread世界\nxreadΩmega".into(),
        "xreadA\nxhasB\r\nreadC".into(),
        "readAreadB".into(),
        "世界hasΩmega".into(),
        "xalpha".into(),
        "xalpha\nbetaZ\nx".into(),
        format!("{}read{}", "x".repeat(4096), "y".repeat(4096)),
        format!("{}alpha", "x".repeat(512)),
        format!("{}alpha\nbetaZ\nx", "x".repeat(512)),
        format!(
            "{}read𐐀Name\n{}hasΩmega\n{}readⅠ",
            "x".repeat(512),
            "世界".repeat(128),
            "x".repeat(512),
        ),
        format!("{misses}readName\n{misses}hasΩmega"),
        misses,
    ] {
        for (ours, reference) in [
            (ClassLines.count(&haystack), &lines),
            (ClassText.count(&haystack), &text),
            (InteriorPrefix.count(&haystack), &interior),
            (NewlineClass.count(&haystack), &newline),
        ] {
            assert_eq!(ours, reference.find_iter(&haystack).count(), "{haystack:?}");
        }
    }
}

#[test]
fn greedy_literal_alternative_lines_preserve_nonoverlapping_counts() {
    const PATTERN: &str = r".*:(alpine|birch|cedar|dogwood):.*";
    regex!(AlternativeLines, r".*:(alpine|birch|cedar|dogwood):.*");
    regex!(AlternativeText, r"(?s).*:(alpine|birch|cedar|dogwood):.*");
    regex!(DecoratedLines, r".*[#@]--[#@].*");
    let lines = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    let text = regex::Regex::new(&format!("(?s){PATTERN}"))
        .expect("test fixture must compile or produce the expected match");
    let decorated = regex::Regex::new(r".*[#@]--[#@].*")
        .expect("test fixture must compile or produce the expected match");
    let misses = "alpine birch cedar dogwood ".repeat(512);
    for haystack in [
        String::new(),
        PATTERN.into(),
        ":alpine:".into(),
        ":alpine::cedar::birch:".into(),
        ":alpine:\n:cedar:\n\n:dogwood:".into(),
        ":alpine\n:\n:birch\r:".into(),
        "雪:cedar:β\r\n:birch:\n末".into(),
        "#--# middle @--@\n@--#".into(),
        "single - characters without double separators".repeat(256),
        misses.clone(),
        format!("{misses}:dogwood:{misses}\n:birch:\n{misses}"),
        format!("{misses}#--#{misses}\n@--#\n{misses}"),
    ] {
        assert_eq!(
            AlternativeLines.count(&haystack),
            lines.find_iter(&haystack).count(),
            "{haystack:?}"
        );
        assert_eq!(
            AlternativeText.count(&haystack),
            text.find_iter(&haystack).count(),
            "{haystack:?}"
        );
        assert_eq!(
            DecoratedLines.count(&haystack),
            decorated.find_iter(&haystack).count(),
            "{haystack:?}"
        );
    }
    for len in [255, 256, 257] {
        let haystack = format!("{}#--#\n@--@", "x".repeat(len - 9));
        assert_eq!(
            DecoratedLines.count(&haystack),
            decorated.find_iter(&haystack).count(),
            "length {len}"
        );
    }
}

#[test]
fn optional_descriptor_prefixes_preserve_count_boundaries() {
    regex!(Descriptors, r"\[*([BCDFIJSZ]|L[^;]*;)");
    let reference = regex::Regex::new(r"\[*([BCDFIJSZ]|L[^;]*;)")
        .expect("test fixture must compile or produce the expected match");
    let sparse = format!("{}BCDFIJSZ{}", "x".repeat(4096), "y".repeat(4096));
    let dense = "BCDFIJSZ".repeat(1024);
    for haystack in [
        "",
        "[",
        "[[[[[[",
        "Ljava/lang/String;",
        "[I[[[Ljava/lang/String;[Z",
        "x[[L世界/Thing;Z",
        "x[[L[IB;C",
        "xLBCDFIJSZ",
        "[[[;B",
        "世界",
        sparse.as_str(),
        dense.as_str(),
    ] {
        assert_eq!(
            Descriptors.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}

#[test]
fn large_mixed_literal_counts_preserve_both_branch_families() {
    const PATTERN: &str = r"app\.|core\.(data|tasks|pipes)\.|vm\.internal\.|net\.service\.(events|logging|workers).|net.storage.codec.Reader|net\.bridge\.|net\.tests\.|net\.cache\.(listeners|store|notifications\.entry)\.|io\.server\.|io\.client\.|args\.|net.storage.tests.RegionStateTest\.";
    regex!(
        LargeMixedLiterals,
        r"app\.|core\.(data|tasks|pipes)\.|vm\.internal\.|net\.service\.(events|logging|workers).|net.storage.codec.Reader|net\.bridge\.|net\.tests\.|net\.cache\.(listeners|store|notifications\.entry)\.|io\.server\.|io\.client\.|args\.|net.storage.tests.RegionStateTest\."
    );
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    let misses = "app core data tasks pipes net service storage codec Reader ".repeat(512);
    for haystack in [
        String::new(),
        "app.core.data.core.tasks.core.pipes.vm.internal.io.server.args.".into(),
        "net.service.events!net🦊storage/codec_Reader".into(),
        "app.net.service.logging!io.client.net.storage.tests.RegionStateTest.args.".into(),
        "net.service.workers\n net\nstorage.codec.Reader app".into(),
        misses.clone(),
        format!("{misses}app.net.service.events!{misses}net🦊storage/codec_Readerargs."),
    ] {
        assert_eq!(
            LargeMixedLiterals.count(&haystack),
            reference.find_iter(&haystack).count(),
            "{haystack:?}"
        );
    }

    regex!(
        OverlappingFixedLiterals,
        r"prefix.closing|prefix|closing|ant\.|ape\.|cat\.|dog\.|eel\.|fox\.|hen\.|ibis\.|jay\.|owl\.|pig\.|rat\.|yak\.|zebra\.|emu\."
    );
    let reference = regex::Regex::new(
        r"prefix.closing|prefix|closing|ant\.|ape\.|cat\.|dog\.|eel\.|fox\.|hen\.|ibis\.|jay\.|owl\.|pig\.|rat\.|yak\.|zebra\.|emu\.",
    )
    .expect("test fixture must compile or produce the expected match");
    for haystack in [
        "prefixXclosing",
        "prefix🦊closing",
        "prefix\nclosing",
        "prefixXclosingprefix🦊closingant.closingprefix",
    ] {
        assert_eq!(
            OverlappingFixedLiterals.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}

#[test]
fn heterogeneous_literal_counts_match_reference() {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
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

#[test]
fn disjoint_literal_pair_counts_match_reference() {
    regex!(DisjointPair, r"ln -s|<\(");
    let reference = regex::Regex::new(r"ln -s|<\(")
        .expect("test fixture must compile or produce the expected match");
    let prose = "jumps over lazy dogs. status=200 path=/a-b ln -x <a (s) ".repeat(64);
    for haystack in [
        "",
        "-s",
        "(",
        "<",
        "ln -s",
        "<(",
        "ln -",
        "n -s<(",
        "ln -sln -s<(<(",
        "<<((ln --s",
        prose.as_str(),
        &format!("ln -s{prose}<("),
        // Matches within the longer literal of the end, which the pair scan
        // leaves to the scalar tail.
        &format!("{prose}<("),
        &format!("{prose}x<("),
        &format!("{prose}ln -s<("),
        &format!("{prose}<(<("),
        // Probe bytes that the short literal shares with the long one.
        &format!("{}ln -s{}<(", "ln".repeat(2048), "ln".repeat(2048)),
    ] {
        assert_eq!(
            DisjointPair.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
    // Matches around the point where dense probe misses switch the scan.
    for at in (60..400).step_by(3) {
        for literal in ["ln -s", "<("] {
            let mut haystack = prose.clone();
            haystack.insert_str(at, literal);
            haystack.insert_str(at + 40, "<(ln -s");
            assert_eq!(
                DisjointPair.count(&haystack),
                reference.find_iter(&haystack).count(),
                "{at} {literal}"
            );
        }
    }
}
