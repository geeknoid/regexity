#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

macro_rules! capture_layout_witness {
    ($matcher:ident, $count:ident, $pattern:literal, $dialect:ident) => {
        regex!($matcher, $pattern, dialect = $dialect);

        fn $count(haystack: &str) -> usize {
            $matcher.count(haystack)
        }
    };
}

capture_layout_witness!(
    Expression491,
    count_491,
    r"( *)#(\S+)(?: +([^ \r\n/;]+))*(?:;;)?( *)(\/\/.*)?$",
    DotNet
);
capture_layout_witness!(
    Expression662,
    count_662,
    r"(.*-----BEGIN CERTIFICATE-----.*-----END CERTIFICATE-----){50}$",
    Pcre
);
capture_layout_witness!(
    Expression749,
    count_749,
    r"(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-((?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\.(?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*))*))?(?:\+([0-9a-zA-Z-]+(?:\.[0-9a-zA-Z-]+)*))?$",
    JavaScript
);
capture_layout_witness!(Expression763, count_763, r"(:\d+(-\d+)?)+$", Pcre);
capture_layout_witness!(Expression1079, count_1079, r"(?:_[0-9]++)+$", Java);
capture_layout_witness!(
    Expression2419,
    count_2419,
    r"([\n\r][^\S\n\r]*)+$",
    JavaScript
);
capture_layout_witness!(
    Expression2625,
    count_2625,
    r"(\.[a-zA-Z0-9]{0,3}[a-zA-Z][a-zA-Z0-9]{0,3})*$",
    Go
);
capture_layout_witness!(Expression2626, count_2626, r"(\.[a-z]{2,4})+$", Pcre);
capture_layout_witness!(
    Expression2718,
    count_2718,
    r"(\d+(?:\.\d+)*)\s*(\([^)]+\))?\Z",
    Pcre
);
capture_layout_witness!(
    Expression2814,
    count_2814,
    r"(\r\n)+## Installer Hashes(\r\n.*)+$",
    DotNet
);
capture_layout_witness!(
    Expression3535,
    count_3535,
    r".+?([-_. ](?<tags>forced|foreign|default|cc|psdh|sdh))*[-_. ](?<iso_code>[a-z]{2,3})([-_. ](?<tags>forced|foreign|default|cc|psdh|sdh))*$",
    DotNet
);
capture_layout_witness!(
    Expression3537,
    count_3537,
    r".+?(\.((?<tags1>forced|foreign|default|cc|psdh|sdh)|(?<iso_code>[a-z]{2,3})))*[-_. ](?<title>[^.]*)(\.((?<tags2>forced|foreign|default|cc|psdh|sdh)|(?<iso_code>[a-z]{2,3})))*$",
    DotNet
);
capture_layout_witness!(
    Expression5447,
    count_5447,
    r"[-_]v?\d+(\.\d+)*(-[a-zA-Z0-9]+(\.\d+)?)?$",
    Rust
);
capture_layout_witness!(
    Expression5797,
    count_5797,
    r"[\w\-@$]+(?:\/[\w\-$]+)+$",
    JavaScript
);
capture_layout_witness!(Expression6047, count_6047, r"[^_]+(_[^_]+)+?\Z", Python);
capture_layout_witness!(
    Expression6802,
    count_6802,
    r"\/([\w\s~$.-]+\.\w+)+$",
    JavaScript
);
capture_layout_witness!(Expression8385, count_8385, r"\w+(\.\w+)*$", Python);
capture_layout_witness!(
    Expression1757,
    count_1757,
    r"(?x)
                \s{4}(?P<opt>-(?:,\s|[^\s])+)
                (?:\s(?P<meta>(?:[^\s]|\s(?!\s))+))?
                (\s{2,}(?P<desc>.+))?
            ",
    Python
);
capture_layout_witness!(
    Expression13171,
    count_13171,
    r"create table .*?\((.*)\)(?:\s*,?\s*(?:WITHOUT\s+ROWID|STRICT))*$",
    Python
);

#[expect(
    clippy::type_complexity,
    reason = "the test matrix records optional match spans and their capture or callback data explicitly"
)]
#[test]
fn generated_capture_layout_witnesses_execute_without_invalid_slot_access() {
    let witnesses: &[(&str, &str, fn(&str) -> usize)] = &[
        (
            "491",
            r"( *)#(\S+)(?: +([^ \r\n/;]+))*(?:;;)?( *)(\/\/.*)?$",
            count_491,
        ),
        (
            "662",
            r"(.*-----BEGIN CERTIFICATE-----.*-----END CERTIFICATE-----){50}$",
            count_662,
        ),
        (
            "749",
            r"(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-((?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\.(?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*))*))?(?:\+([0-9a-zA-Z-]+(?:\.[0-9a-zA-Z-]+)*))?$",
            count_749,
        ),
        ("763", r"(:\d+(-\d+)?)+$", count_763),
        ("1079", r"(?:_[0-9]++)+$", count_1079),
        ("2419", r"([\n\r][^\S\n\r]*)+$", count_2419),
        (
            "2625",
            r"(\.[a-zA-Z0-9]{0,3}[a-zA-Z][a-zA-Z0-9]{0,3})*$",
            count_2625,
        ),
        ("2626", r"(\.[a-z]{2,4})+$", count_2626),
        ("2718", r"(\d+(?:\.\d+)*)\s*(\([^)]+\))?\Z", count_2718),
        ("2814", r"(\r\n)+## Installer Hashes(\r\n.*)+$", count_2814),
        (
            "3535",
            r".+?([-_. ](?<tags>forced|foreign|default|cc|psdh|sdh))*[-_. ](?<iso_code>[a-z]{2,3})([-_. ](?<tags>forced|foreign|default|cc|psdh|sdh))*$",
            count_3535,
        ),
        (
            "3537",
            r".+?(\.((?<tags1>forced|foreign|default|cc|psdh|sdh)|(?<iso_code>[a-z]{2,3})))*[-_. ](?<title>[^.]*)(\.((?<tags2>forced|foreign|default|cc|psdh|sdh)|(?<iso_code>[a-z]{2,3})))*$",
            count_3537,
        ),
        (
            "5447",
            r"[-_]v?\d+(\.\d+)*(-[a-zA-Z0-9]+(\.\d+)?)?$",
            count_5447,
        ),
        ("5797", r"[\w\-@$]+(?:\/[\w\-$]+)+$", count_5797),
        ("6047", r"[^_]+(_[^_]+)+?\Z", count_6047),
        ("6802", r"\/([\w\s~$.-]+\.\w+)+$", count_6802),
        ("8385", r"\w+(\.\w+)*$", count_8385),
        (
            "1757",
            r"(?x)
                \s{4}(?P<opt>-(?:,\s|[^\s])+)
                (?:\s(?P<meta>(?:[^\s]|\s(?!\s))+))?
                (\s{2,}(?P<desc>.+))?
            ",
            count_1757,
        ),
        (
            "13171",
            r"create table .*?\((.*)\)(?:\s*,?\s*(?:WITHOUT\s+ROWID|STRICT))*$",
            count_13171,
        ),
    ];

    for &(index, pattern, count) in witnesses {
        let expected_empty = usize::from(index == "2625");
        assert_eq!(
            count(""),
            expected_empty,
            "expression corpus index {index}, empty"
        );
        let _ = count(pattern);
    }
}
