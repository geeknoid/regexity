#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const SINGLE_TAG_PATTERN: &str = r"<(?:[\w-]+:)?MainStereoscopicPicture(?:\s[^>]*)?>([\s\S]*?)</(?:[\w-]+:)?MainStereoscopicPicture>";
const MAIN_TAG_PATTERN: &str = r"<(?:[\w-]+:)?(?:MainPicture|MainSound|MainSubtitle|MainStereoscopicPicture|(?:Main)?ClosedCaption|MainImage|AuxData)(?:\s[^>]*)?>([\s\S]*?)</(?:[\w-]+:)?(?:MainPicture|MainSound|MainSubtitle|MainStereoscopicPicture|(?:Main)?ClosedCaption|MainImage|AuxData)>";
const OPEN_FILE_PATTERN: &str =
    r#"(?s)<(?:tool_call\s+name="open_file"\s*|open_file\s*)>\s*<path>(.*?)</path>"#;
const FIELDS_PATTERN: &str = r">\s*([^<>:]{2,30}):\s*<[^>]*>\s*([^<>]{1,50}?)\s*<";
const TAG_PATTERN: &str = r"<[^>]+>";

regex!(
    SingleTag,
    r"<(?:[\w-]+:)?MainStereoscopicPicture(?:\s[^>]*)?>([\s\S]*?)</(?:[\w-]+:)?MainStereoscopicPicture>"
);
regex!(
    MainTag,
    r"<(?:[\w-]+:)?(?:MainPicture|MainSound|MainSubtitle|MainStereoscopicPicture|(?:Main)?ClosedCaption|MainImage|AuxData)(?:\s[^>]*)?>([\s\S]*?)</(?:[\w-]+:)?(?:MainPicture|MainSound|MainSubtitle|MainStereoscopicPicture|(?:Main)?ClosedCaption|MainImage|AuxData)>"
);
regex!(
    OpenFile,
    r#"(?s)<(?:tool_call\s+name="open_file"\s*|open_file\s*)>\s*<path>(.*?)</path>"#
);
regex!(
    MarkupFields,
    r">\s*([^<>:]{2,30}):\s*<[^>]*>\s*([^<>]{1,50}?)\s*<",
    dialect = Python
);
regex!(Tag, r"<[^>]+>");

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn assert_parity<R: Regex>(matcher: R, pattern: &str, haystack: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        matcher
            .find_iter(haystack)
            .map(|matched| matched.range())
            .collect::<Vec<_>>(),
        reference
            .find_iter(haystack)
            .map(|matched| matched.range())
            .collect::<Vec<_>>(),
        "{haystack:?}"
    );
    assert_eq!(
        matcher.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
}

#[test]
fn paired_tags_handle_namespaces_attributes_nesting_and_malformed_input() {
    for haystack in [
        "",
        "<MainStereoscopicPicture>x</MainStereoscopicPicture>",
        "<ns:MainStereoscopicPicture>x</MainStereoscopicPicture>",
        "<MainStereoscopicPicture>x</ns:MainStereoscopicPicture>",
        "<名字-1:MainStereoscopicPicture\u{2003}id='x'>\nbody\n</別:MainStereoscopicPicture>",
        "<MainStereoscopicPicture><MainStereoscopicPicture>x</MainStereoscopicPicture></MainStereoscopicPicture>",
        "<MainStereoscopicPicture>",
        "<MainStereoscopicPicture x",
        "<bad:part:MainStereoscopicPicture>x</MainStereoscopicPicture>",
        "<MainStereoscopicPicture>x</Other>",
        "<MainStereoscopicPicture>a</MainStereoscopicPicture><MainStereoscopicPicture>b</MainStereoscopicPicture>",
    ] {
        assert_parity(SingleTag, SINGLE_TAG_PATTERN, haystack);
    }

    for haystack in [
        "<MainPicture>x</MainSound>",
        "<ns:MainSubtitle a='b'>x</other:AuxData>",
        "<ClosedCaption>x</MainClosedCaption>",
        "<MainClosedCaption>x</ClosedCaption>",
        "<MainPicture><MainSound>x</MainSound></MainPicture>",
        "<Main>x</MainPicture>",
        "<AuxData>x</Unknown>",
        &"<MainImage>x</AuxData>".repeat(128),
    ] {
        assert_parity(MainTag, MAIN_TAG_PATTERN, haystack);
    }
}

#[test]
fn fixed_markup_openers_use_the_earliest_inner_close() {
    for haystack in [
        "",
        r"<open_file><path>a</path>",
        "<open_file   > \n<path>a\nb</path>",
        r#"<tool_call name="open_file"><path>a</path>"#,
        "<tool_call\u{2003}name=\"open_file\"\u{2003}>\u{2003}<path>x</path>",
        r"<open_file><path>a</path>tail</path>",
        r"<open_file><path><path>x</path></path>",
        r#"<tool_call name="other"><path>x</path>"#,
        r#"<tool_callname="open_file"><path>x</path>"#,
        r"<open_file><path>x",
        &r"<open_file><path>x</path>".repeat(128),
    ] {
        assert_parity(OpenFile, OPEN_FILE_PATTERN, haystack);
    }
}

#[test]
fn bounded_excluded_fields_preserve_whitespace_splits_and_bounds() {
    for haystack in [
        "",
        ">ab:<x>c<",
        ">  ab: <x>  c  <",
        ">\u{2003}\u{2003}:\u{2003}<x>\u{2003}\u{2003}<",
        ">ab:<x>  value  <",
        ">ab:<nested < text>value<",
        ">a:<x>c<",
        ">ab:<x><",
        ">ab:<x>c>",
        &format!(">{}:<x>c<", "a".repeat(30)),
        &format!(">{}:<x>c<", "a".repeat(31)),
        &format!(">ab:<x>{}<", "a".repeat(50)),
        &format!(">ab:<x>{}<", "a".repeat(51)),
        &">ab:<x>c<".repeat(128),
    ] {
        assert_parity(MarkupFields, FIELDS_PATTERN, haystack);
    }
    assert_eq!(MarkupFields.count(">\u{1c}\u{1c}:\u{1c}<x>\u{1c}<"), 1);
}

#[test]
fn simple_tags_preserve_nonempty_and_nonoverlapping_semantics() {
    for haystack in [
        "",
        "<>",
        "<x>",
        "<<>",
        "<x><y>",
        "<x<y>",
        "<x",
        &"<x>".repeat(128),
    ] {
        assert_parity(Tag, TAG_PATTERN, haystack);
    }
}
