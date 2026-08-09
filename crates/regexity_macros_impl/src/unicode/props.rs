//! Build-time resolution of Unicode `\p{...}` properties — boolean properties
//! (`\p{Emoji}`), scripts (`\p{Greek}`, `\p{Script=Latin}`), script extensions
//! (`\p{scx=Latin}`), and the Age property (`\p{age=3.0}`) — into baked code-point
//! ranges.
//!
//! All three categories are resolved through `regex-syntax`'s build-time Unicode
//! tables (`unicode-bool`, `unicode-script`, `unicode-age`), keeping boolean
//! properties, scripts, script extensions, and cumulative `age=V` ("assigned in
//! Unicode V or earlier") on the same zero-dependency Unicode release as the
//! `regex` crate.
//!
//! The data crate is used **only** here, at code-generation time: a matched
//! property is expanded into concrete `(char, char)` ranges emitted as plain range
//! checks in the generated matcher. The runtime crate carries no Unicode property
//! or script tables for these.

#![cfg_attr(
    not(feature = "unicode-properties"),
    allow(
        unused,
        reason = "stubs and shared helpers unused when a category is off"
    )
)]

use std::cell::RefCell;
use std::rc::Rc;

use crate::bounded_cache::BoundedCache;

type PropertyRangeCache = BoundedCache<Rc<str>, Option<Rc<[(char, char)]>>>;

thread_local! {
    static PROPERTY_RANGES: RefCell<PropertyRangeCache> =
        RefCell::new(BoundedCache::default());
}

/// Resolve a `\p{...}` property name to baked code-point ranges, if it names a
/// supported boolean property, a script, a script-extensions set, or an Age
/// value. Returns `None` for names resolved by other means at runtime (general
/// categories and `Is<Block>` blocks), for unrecognized names, and for names
/// whose category feature is switched off — see [`required_feature`].
pub(crate) fn property_to_ranges(name: &str) -> Option<Rc<[(char, char)]>> {
    if name.len() > 128 {
        return resolve_property_ranges(name).map(Rc::from);
    }
    if let Some(ranges) = PROPERTY_RANGES.with(|cache| cache.borrow().get(name).cloned()) {
        return ranges;
    }
    let ranges: Option<Rc<[(char, char)]>> = resolve_property_ranges(name).map(Rc::from);
    PROPERTY_RANGES.with(|cache| {
        cache
            .borrow_mut()
            .insert(Rc::<str>::from(name), ranges.clone());
    });
    ranges
}

fn resolve_property_ranges(name: &str) -> Option<Vec<(char, char)>> {
    // Three names that are not in the UCD at all but that every engine with
    // `\p{...}` offers, and that no cargo feature gates because they need no
    // table: `regex::Regex::new(r"\p{ASCII}")` and `r"\p{Any}"` both compile,
    // and Perl and Java accept the same two.
    let mut buf = [0u8; 64];
    if let Some(norm) = normalize_ascii(name, &mut buf) {
        match norm {
            "ascii" => return Some(vec![('\0', '\u{7F}')]),
            "any" => return Some(vec![('\0', char::MAX)]),
            _ => {}
        }
    }
    if let Some(r) = boolean_property_ranges(name) {
        return Some(r);
    }
    // `key=value` forms: scripts and script extensions.
    if let Some((key, value)) = name.split_once('=') {
        let norm_key = normalize_ascii(key, &mut buf)?;
        return match norm_key {
            "scx" | "scriptextensions" => script_ranges(value, true),
            "sc" | "script" => script_ranges(value, false),
            "age" => age_ranges(value),
            _ => None,
        };
    }
    // A bare script name (`\p{Greek}`); `get_loose` yields `None` for non-scripts,
    // so general categories and blocks fall through.
    script_ranges(name, false)
}

/// Stub used when `unicode-bool` is off; the caller turns the `None` into a
/// compile error naming the feature.
#[cfg(not(feature = "unicode-bool"))]
fn boolean_property_ranges(_name: &str) -> Option<Vec<(char, char)>> {
    None
}

/// If `name` is a supported boolean Unicode property, return its code-point ranges.
/// Names are matched loosely (case-insensitive, ignoring `_`/`-`/spaces) per UCD
/// convention, so `White_Space`, `whitespace`, and `WSpace` all resolve.
#[cfg(feature = "unicode-bool")]
fn boolean_property_ranges(name: &str) -> Option<Vec<(char, char)>> {
    let mut buf = [0u8; 64];
    let canonical = match normalize_ascii(name, &mut buf)? {
        "emoji" => "Emoji",
        "emojipresentation" | "epres" => "Emoji_Presentation",
        "emojimodifier" | "emod" => "Emoji_Modifier",
        "emojimodifierbase" | "ebase" => "Emoji_Modifier_Base",
        "emojicomponent" | "ecomp" => "Emoji_Component",
        "regionalindicator" | "ri" => "Regional_Indicator",
        "dash" => "Dash",
        "diacritic" | "dia" => "Diacritic",
        "hexdigit" | "hex" => "Hex_Digit",
        "asciihexdigit" | "ahex" => "ASCII_Hex_Digit",
        "quotationmark" | "qmark" => "Quotation_Mark",
        "math" => "Math",
        "alphabetic" | "alpha" => "Alphabetic",
        "whitespace" | "wspace" | "space" => "White_Space",
        "uppercase" | "upper" => "Uppercase",
        "lowercase" | "lower" => "Lowercase",
        "cased" => "Cased",
        "caseignorable" | "ci" => "Case_Ignorable",
        "ideographic" | "ideo" => "Ideographic",
        "unifiedideograph" | "uideo" => "Unified_Ideograph",
        "idstart" | "ids" => "ID_Start",
        "idcontinue" | "idc" => "ID_Continue",
        "xidstart" | "xids" => "XID_Start",
        "xidcontinue" | "xidc" => "XID_Continue",
        "graphemebase" | "grbase" => "Grapheme_Base",
        "graphemeextend" | "grext" => "Grapheme_Extend",
        "defaultignorablecodepoint" | "di" => "Default_Ignorable_Code_Point",
        "noncharactercodepoint" | "nchar" => "Noncharacter_Code_Point",
        "joincontrol" | "joinc" => "Join_Control",
        "variationselector" | "vs" => "Variation_Selector",
        "bidicontrol" | "bidic" => "Bidi_Control",
        "bidimirrored" | "bidim" => "Bidi_Mirrored",
        "softdotted" | "sd" => "Soft_Dotted",
        "deprecated" | "dep" => "Deprecated",
        "extender" | "ext" => "Extender",
        "logicalorderexception" | "loe" => "Logical_Order_Exception",
        "patternsyntax" | "patsyn" => "Pattern_Syntax",
        "patternwhitespace" | "patws" => "Pattern_White_Space",
        "sentenceterminal" | "sterm" => "Sentence_Terminal",
        "terminalpunctuation" | "term" => "Terminal_Punctuation",
        "changeswhenlowercased" | "cwl" => "Changes_When_Lowercased",
        "changeswhenuppercased" | "cwu" => "Changes_When_Uppercased",
        "changeswhentitlecased" | "cwt" => "Changes_When_Titlecased",
        "changeswhencasefolded" | "cwcf" => "Changes_When_Casefolded",
        "changeswhencasemapped" | "cwcm" => "Changes_When_Casemapped",
        _ => return None,
    };
    regex_syntax_ranges(&format!("\\p{{{canonical}}}"))
}

/// Stub used when `unicode-script` is off. See `boolean_property_ranges`.
#[cfg(not(feature = "unicode-script"))]
fn script_ranges(_name: &str, _extensions: bool) -> Option<Vec<(char, char)>> {
    None
}

/// Resolve a script name (loosely matched, e.g. `Latin`/`Latn`/`grek`) to the
/// code-point ranges of its primary script, or — when `extensions` — its script
/// extensions set.
#[cfg(feature = "unicode-script")]
fn script_ranges(name: &str, extensions: bool) -> Option<Vec<(char, char)>> {
    let value = name.trim();
    if value.is_empty()
        || !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b' '))
    {
        return None;
    }
    // `regex-syntax` strips a leading `is` prefix during UAX44-LM2 script-value
    // normalization; reject it here so dialect-specific `Is` handling in the
    // parser (`.NET` reserves `Is*` strictly for blocks) stays authoritative.
    let mut buf = [0u8; 64];
    if normalize_ascii(value, &mut buf)?.starts_with("is") {
        return None;
    }
    let key = if extensions { "scx" } else { "sc" };
    regex_syntax_ranges(&format!("\\p{{{key}={value}}}"))
}

/// Stub used when `unicode-age` is off. See `boolean_property_ranges`.
#[cfg(not(feature = "unicode-age"))]
fn age_ranges(_value: &str) -> Option<Vec<(char, char)>> {
    None
}

/// Resolve `\p{age=V}` to the code points assigned in Unicode version `V` or
/// earlier.
///
/// The value is validated before interpolation so that a hostile or malformed
/// name cannot smuggle regex syntax into the synthetic pattern; anything left
/// over is a version `regex-syntax` itself rejects, which surfaces as `None`
/// and then as a compile error at the call site.
#[cfg(feature = "unicode-age")]
fn age_ranges(value: &str) -> Option<Vec<(char, char)>> {
    let value = value.trim();
    if value.is_empty()
        || !value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    {
        return None;
    }
    regex_syntax_ranges(&format!("\\p{{age={value}}}"))
}

#[cfg(any(
    feature = "unicode-bool",
    feature = "unicode-script",
    feature = "unicode-age"
))]
fn regex_syntax_ranges(pattern: &str) -> Option<Vec<(char, char)>> {
    let hir = regex_syntax::parse(pattern).ok()?;
    non_empty(unicode_class_ranges(hir.kind())?)
}

/// The code-point ranges of a parsed Unicode class, or `None` for any other
/// expression. `\p{...}` parses to a Unicode class or not at all, so only a
/// `regex-syntax` change would produce anything else here.
#[cfg(any(
    feature = "unicode-bool",
    feature = "unicode-script",
    feature = "unicode-age"
))]
fn unicode_class_ranges(kind: &regex_syntax::hir::HirKind) -> Option<Vec<(char, char)>> {
    match kind {
        regex_syntax::hir::HirKind::Class(regex_syntax::hir::Class::Unicode(class)) => {
            Some(class.iter().map(|r| (r.start(), r.end())).collect())
        }
        _ => None,
    }
}

/// Whether `name` uses a `key=value` form whose **key** is one this module owns.
///
/// Used to tell "unknown property" from "known property, bad value": for a known
/// key an unresolvable value has to be a compile error, because falling through
/// to runtime general-category resolution would silently match nothing.
pub(crate) fn is_known_property_key(name: &str) -> bool {
    let mut buf = [0u8; 64];
    name.split_once('=').is_some_and(|(key, _)| {
        matches!(
            normalize_ascii(key, &mut buf),
            Some("scx" | "scriptextensions" | "sc" | "script" | "age")
        )
    })
}

/// Loosely normalize an ASCII UCD property name into `buf`: lowercase,
/// dropping `_`, `-`, and spaces. Returns `None` if `name` contains non-ASCII
/// bytes or exceeds `buf.len()` normalized bytes (no canonical UCD alias does).
fn normalize_ascii<'a>(name: &str, buf: &'a mut [u8; 64]) -> Option<&'a str> {
    let mut len = 0;
    for b in name.bytes() {
        if matches!(b, b'_' | b'-' | b' ') {
            continue;
        }
        if !b.is_ascii() || len == buf.len() {
            return None;
        }
        buf[len] = b.to_ascii_lowercase();
        len += 1;
    }
    core::str::from_utf8(&buf[..len]).ok()
}

/// Loosely normalize a UCD property name: lowercase, dropping `_`, `-`, and spaces.
#[cfg(test)]
fn normalize(name: &str) -> String {
    let mut buf = [0u8; 64];
    if let Some(norm) = normalize_ascii(name, &mut buf) {
        return norm.to_owned();
    }
    name.chars()
        .filter(|c| !matches!(c, '_' | '-' | ' '))
        .flat_map(char::to_lowercase)
        .collect()
}

/// Whether a `\p{Name}` is one the runtime can resolve without any build-time
/// table: the `std`-backed boolean properties and the general categories. Such a
/// name is unaffected by the category features, so it must never be reported as
/// needing one.
///
/// This is also the test for whether an otherwise unresolved name is worth
/// emitting at all: a name the runtime does not know compiles into a predicate
/// that is unconditionally false, so the caller rejects it instead.
///
/// The spellings below must match the runtime's `in_unicode_category` exactly.
/// It applies no name normalization, so admitting `alphabetic` here — which the
/// runtime would not answer — would reintroduce the never-matching class this
/// guards against.
pub(crate) fn is_runtime_category(name: &str) -> bool {
    matches!(
        name,
        // `std`-backed boolean properties (kept in sync with the runtime).
        "Alphabetic"
            | "Alpha"
            | "White_Space"
            | "WSpace"
            | "space"
            | "Uppercase"
            | "Upper"
            | "Lowercase"
            | "Lower"
            | "ASCII_Hex_Digit"
            | "AHex"
            | "Alphanumeric"
            | "Alnum"
    ) || crate::unicode::categories::category_mask(name).is_some()
}

/// The cargo feature that would be needed to resolve `\p{Name}`, for a name that
/// [`property_to_ranges`] declined.
///
/// Only ever called on that failure path, so it answers "which table is missing"
/// rather than "which table was used". Returning the *specific* feature matters:
/// with the categories split, "enable `unicode-properties`" would be advice to
/// re-enable three sets of tables to get one of them.
///
/// Returns `None` when the name needs no build-time table at all (a runtime
/// category), when it already resolves, or when its category is enabled and the
/// name is simply unrecognized — the caller reports that case instead.
pub(crate) fn required_feature(name: &str) -> Option<&'static str> {
    // Resolvable names need nothing. Checking this here rather than relying on
    // the caller keeps the elimination below from mis-attributing a name that
    // this build handles perfectly well.
    if is_runtime_category(name)
        || crate::unicode::blocks::block_ranges(name).is_some()
        || property_to_ranges(name).is_some()
    {
        return None;
    }
    // A `key=value` form names its own category outright.
    if let Some((key, _)) = name.split_once('=') {
        let mut buf = [0u8; 64];
        return match normalize_ascii(key, &mut buf)? {
            "age" => cfg!(not(feature = "unicode-age")).then_some("unicode-age"),
            "sc" | "script" | "scx" | "scriptextensions" => {
                cfg!(not(feature = "unicode-script")).then_some("unicode-script")
            }
            _ => None,
        };
    }
    // A bare name is either a script (`\p{Greek}`) or a boolean property
    // (`\p{Emoji}`), and the two name spaces are only told apart by the lookup
    // tables themselves — which are precisely what is missing on this path. So
    // narrow it by elimination: if exactly one of the two categories is off, an
    // unresolved bare name can only belong to that one. If both are off the
    // question is genuinely unanswerable here, and naming the umbrella is the
    // honest answer rather than a coin flip between two specific features.
    bare_name_feature(
        cfg!(feature = "unicode-bool"),
        cfg!(feature = "unicode-script"),
    )
}

/// The feature to blame for an unresolved bare `\p{Name}`, given which of the
/// two candidate feature groups this build has.
const fn bare_name_feature(has_bool: bool, has_script: bool) -> Option<&'static str> {
    match (has_bool, has_script) {
        (true, true) => None,
        (true, false) => Some("unicode-script"),
        (false, true) => Some("unicode-bool"),
        (false, false) => Some("unicode-properties"),
    }
}

#[cfg(any(
    feature = "unicode-bool",
    feature = "unicode-script",
    feature = "unicode-age"
))]
fn non_empty(ranges: Vec<(char, char)>) -> Option<Vec<(char, char)>> {
    (!ranges.is_empty()).then_some(ranges)
}

#[cfg(all(test, feature = "unicode-properties"))]
mod tests {
    use super::{
        age_ranges, boolean_property_ranges, is_known_property_key, non_empty, normalize,
        property_to_ranges, resolve_property_ranges, script_ranges, unicode_class_ranges,
    };

    #[test]
    fn normalize_drops_separators_and_lowercases() {
        assert_eq!(normalize("White_Space"), "whitespace");
        assert_eq!(normalize("ASCII-Hex Digit"), "asciihexdigit");
        assert_eq!(normalize("UPPER"), "upper");
        assert_eq!(normalize("XID_Start"), "xidstart");
    }

    #[test]
    fn every_boolean_property_arm_resolves() {
        // One representative name per arm; deleting any arm makes it resolve to
        // `None`. Each property has a non-empty code-point set.
        let names = [
            "Emoji",
            "Emoji_Presentation",
            "Emoji_Modifier",
            "Emoji_Modifier_Base",
            "Emoji_Component",
            "Regional_Indicator",
            "Dash",
            "Diacritic",
            "Hex_Digit",
            "ASCII_Hex_Digit",
            "Quotation_Mark",
            "Math",
            "Alphabetic",
            "White_Space",
            "Uppercase",
            "Lowercase",
            "Cased",
            "Case_Ignorable",
            "Ideographic",
            "Unified_Ideograph",
            "ID_Start",
            "ID_Continue",
            "XID_Start",
            "XID_Continue",
            "Grapheme_Base",
            "Grapheme_Extend",
            "Default_Ignorable_Code_Point",
            "Noncharacter_Code_Point",
            "Join_Control",
            "Variation_Selector",
            "Bidi_Control",
            "Bidi_Mirrored",
            "Soft_Dotted",
            "Deprecated",
            "Extender",
            "Logical_Order_Exception",
            "Pattern_Syntax",
            "Pattern_White_Space",
            "Sentence_Terminal",
            "Terminal_Punctuation",
            "Changes_When_Lowercased",
            "Changes_When_Uppercased",
            "Changes_When_Titlecased",
            "Changes_When_Casefolded",
            "Changes_When_Casemapped",
        ];
        for name in names {
            let r = boolean_property_ranges(name);
            assert!(r.is_some(), "boolean property {name} should resolve");
            assert!(!r.unwrap().is_empty(), "{name} should be non-empty");
            // The public dispatcher resolves it too.
            assert!(property_to_ranges(name).is_some(), "dispatcher {name}");
        }
    }

    #[test]
    fn boolean_property_aliases_and_unknown() {
        // Aliases resolve to the same arm.
        assert!(boolean_property_ranges("WSpace").is_some());
        assert!(boolean_property_ranges("space").is_some());
        assert!(boolean_property_ranges("AHex").is_some());
        assert!(boolean_property_ranges("alpha").is_some());
        // Unknown property names fall through to `None`.
        assert!(boolean_property_ranges("definitely_not_a_property").is_none());
    }

    #[test]
    fn cached_properties_preserve_dispatch_and_owned_results() {
        for name in [
            "ASCII",
            "Any",
            "Greek",
            "sc=Greek",
            "scx=Greek",
            "age=3.0",
            "Lu",
            "not_a_property",
        ] {
            let expected = resolve_property_ranges(name);
            assert_eq!(
                property_to_ranges(name).as_deref(),
                expected.as_deref(),
                "{name}"
            );
            assert_eq!(
                property_to_ranges(name).as_deref(),
                expected.as_deref(),
                "{name}"
            );
        }
        let first = property_to_ranges("ASCII").unwrap();
        let second = property_to_ranges("ASCII").unwrap();
        assert!(std::rc::Rc::ptr_eq(&first, &second));
        assert_eq!(
            property_to_ranges("ASCII").as_deref(),
            resolve_property_ranges("ASCII").as_deref()
        );
    }

    #[test]
    fn property_to_ranges_scripts_and_dispatch() {
        // Bare script name.
        assert!(property_to_ranges("Latin").is_some());
        assert!(property_to_ranges("Greek").is_some());
        // `key=value` script / script-extension forms.
        assert!(property_to_ranges("sc=Greek").is_some());
        assert!(property_to_ranges("script=Latin").is_some());
        assert!(property_to_ranges("scx=Greek").is_some());
        assert!(property_to_ranges("scriptextensions=Latin").is_some());
        // Unknown key, unknown script, and general-category names -> None.
        assert!(property_to_ranges("bogus=Latin").is_none());
        assert!(property_to_ranges("NotARealScript").is_none());
        assert!(property_to_ranges("Lu").is_none());
    }

    #[test]
    fn script_ranges_primary_vs_extensions() {
        assert!(script_ranges("Latin", false).is_some());
        assert!(script_ranges("Latin", true).is_some());
        assert!(script_ranges("Khitan Small Script", false).is_some());
        assert!(script_ranges("NotAScript", false).is_none());
        // Strict isolation: non-script names, `Is`-prefixed script names
        // (handled dialect-specifically by the parser), and syntax-smuggling
        // inputs are rejected.
        assert!(boolean_property_ranges("Greek").is_none());
        for bad in [
            "",
            "   ",
            "Emoji",
            "Lu",
            "IsLatin",
            "IsDeseret",
            "is_latin",
            "Latin}|(",
            "Latin\\",
            "*",
        ] {
            assert!(script_ranges(bad, false).is_none(), "{bad:?}");
            assert!(script_ranges(bad, true).is_none(), "{bad:?}");
        }
    }

    #[test]
    fn non_empty_helper() {
        assert!(non_empty(Vec::new()).is_none());
        assert_eq!(non_empty(vec![('a', 'b')]), Some(vec![('a', 'b')]));
    }

    #[test]
    fn age_resolves_loosely_and_is_cumulative() {
        // Both spellings `regex` accepts, and the `Age=` key spelling.
        let dotted = age_ranges("3.0").expect("age=3.0");
        assert_eq!(age_ranges("V3_0").as_ref(), Some(&dotted));
        assert_eq!(
            property_to_ranges("Age=3.0").as_deref(),
            Some(dotted.as_slice())
        );
        assert_eq!(
            property_to_ranges("age = 3.0").as_deref(),
            Some(dotted.as_slice())
        );

        // `age=V` is "assigned in V or earlier", so the sets nest strictly.
        let v11 = age_ranges("1.1").expect("age=1.1");
        let count = |rs: &[(char, char)]| -> u32 {
            rs.iter().map(|(a, b)| *b as u32 - *a as u32 + 1).sum()
        };
        assert!(count(&v11) < count(&dotted), "1.1 must be a subset of 3.0");

        // U+0250 (LATIN SMALL LETTER TURNED A) arrived in 1.1; U+0220 in 3.2.
        let has = |rs: &[(char, char)], c: char| rs.iter().any(|(a, b)| (*a..=*b).contains(&c));
        assert!(has(&v11, '\u{0250}'));
        assert!(has(&dotted, '\u{0250}'));
        assert!(!has(&dotted, '\u{0220}'));
        assert!(has(&age_ranges("3.2").unwrap(), '\u{0220}'));
    }

    #[test]
    fn age_rejects_bad_values_without_panicking() {
        // Unknown version.
        assert!(age_ranges("99.0").is_none());
        // Empty, and values that could otherwise smuggle regex syntax into the
        // synthetic `\p{age=…}` pattern handed to `regex-syntax`.
        for bad in ["", "   ", "3.0}|(", "3.0\\", "*"] {
            assert!(age_ranges(bad).is_none(), "{bad:?} must not resolve");
        }
    }

    #[test]
    fn known_property_keys_are_distinguished_from_plain_names() {
        for name in [
            "age=3.0",
            "Age=99.0",
            "sc=Latin",
            "Script=Nope",
            "scx=Latin",
        ] {
            assert!(is_known_property_key(name), "{name}");
        }
        // No `=`, or an `=` under a key we do not own: not ours to reject.
        for name in ["Greek", "L", "IsGreek", "blk=Greek", "gc=Lu"] {
            assert!(!is_known_property_key(name), "{name}");
        }
    }

    #[cfg(feature = "unicode-age")]
    #[test]
    fn unicode_class_ranges_only_accepts_a_class() {
        let class = regex_syntax::parse(r"\p{age=1.1}").unwrap();
        assert!(unicode_class_ranges(class.kind()).is_some_and(|r| !r.is_empty()));
        // Anything that is not a Unicode class has no code-point ranges to report.
        let literal = regex_syntax::parse("ab").unwrap();
        assert_eq!(unicode_class_ranges(literal.kind()), None);
    }

    #[cfg(feature = "unicode-age")]
    #[test]
    fn age_rejects_values_that_could_smuggle_syntax() {
        // Only version-like characters are interpolated into the synthetic pattern.
        assert_eq!(age_ranges(""), None);
        assert_eq!(age_ranges("   "), None);
        assert_eq!(age_ranges(r"1.1}|\p{L"), None);
        // A version `regex-syntax` itself rejects also yields `None`.
        assert_eq!(age_ranges("99.9"), None);
        assert!(age_ranges("1.1").is_some());
    }
}

/// Exercised under every feature combination, so each assertion is written as
/// "what this build should do" rather than assuming the default set is on.
#[cfg(test)]
mod feature_tests {
    use super::{bare_name_feature, is_runtime_category, property_to_ranges, required_feature};

    #[test]
    fn a_bare_name_is_blamed_on_the_one_missing_feature_group() {
        assert_eq!(bare_name_feature(true, true), None);
        assert_eq!(bare_name_feature(true, false), Some("unicode-script"));
        assert_eq!(bare_name_feature(false, true), Some("unicode-bool"));
        assert_eq!(bare_name_feature(false, false), Some("unicode-properties"));
    }

    /// One representative name per category, and the feature that resolves it.
    const SAMPLES: &[(&str, &str, bool)] = &[
        ("Emoji", "unicode-bool", cfg!(feature = "unicode-bool")),
        ("Greek", "unicode-script", cfg!(feature = "unicode-script")),
        (
            "Script=Latin",
            "unicode-script",
            cfg!(feature = "unicode-script"),
        ),
        (
            "scx=Latin",
            "unicode-script",
            cfg!(feature = "unicode-script"),
        ),
        ("age=3.0", "unicode-age", cfg!(feature = "unicode-age")),
    ];

    /// A category is resolvable exactly when its own feature is on, and off
    /// categories do not drag each other down: this is the whole point of the
    /// split, and a single umbrella `cfg` would silently pass it.
    #[test]
    fn each_category_resolves_iff_its_feature_is_enabled() {
        for &(name, feature, enabled) in SAMPLES {
            assert_eq!(
                property_to_ranges(name).is_some(),
                enabled,
                "\\p{{{name}}} with `{feature}` = {enabled}"
            );
        }
    }

    /// The diagnostic must name the one feature that would fix it. Naming the
    /// umbrella instead would tell a caller to re-enable three sets of tables to
    /// get one.
    ///
    /// The single exception is a bare name with *both* `unicode-bool` and
    /// `unicode-script` off: a bare name is a script or a boolean property, and
    /// nothing left in the build can say which, so the umbrella is the honest
    /// answer. A `key=value` form always names its own category and so is exact
    /// in every configuration.
    #[test]
    fn a_disabled_category_reports_its_own_feature() {
        let both_off = !cfg!(feature = "unicode-bool") && !cfg!(feature = "unicode-script");
        for &(name, feature, enabled) in SAMPLES {
            let required = required_feature(name);
            if enabled {
                assert_eq!(
                    required, None,
                    "\\p{{{name}}} resolves, so nothing is needed"
                );
            } else if both_off && !name.contains('=') {
                assert_eq!(required, Some("unicode-properties"), "\\p{{{name}}}");
            } else {
                assert_eq!(required, Some(feature), "\\p{{{name}}}");
            }
        }
    }

    /// Names the runtime resolves on its own are unaffected by every one of
    /// these features, so they must never be reported as needing one however the
    /// build is configured.
    #[test]
    fn runtime_categories_never_require_a_feature() {
        for name in [
            "L",
            "Lu",
            "Nd",
            "Letter",
            "Number",
            "Alphabetic",
            "White_Space",
        ] {
            assert!(is_runtime_category(name), "{name}");
            assert_eq!(required_feature(name), None, "{name}");
        }
        // A block is resolved from a build-time table that no feature gates, so
        // it is not a runtime category but must equally never be blamed on one.
        assert!(!is_runtime_category("IsGreek"));
        assert_eq!(required_feature("IsGreek"), None);
    }

    /// Every name this predicate admits must be one the runtime actually
    /// answers, or the parser would let through exactly the never-matching class
    /// the predicate exists to reject. The runtime is the oracle: a name it
    /// recognizes matches at least one character in the sweep below, and one it
    /// does not silently matches none.
    #[test]
    fn every_admitted_name_matches_something_at_runtime() {
        for name in [
            "Alphabetic",
            "Alpha",
            "White_Space",
            "WSpace",
            "space",
            "Uppercase",
            "Upper",
            "Lowercase",
            "Lower",
            "ASCII_Hex_Digit",
            "AHex",
            "Alphanumeric",
            "Alnum",
            "L",
            "Lu",
            "Nd",
            "Zs",
            "Letter",
            "Mark",
            "Number",
            "Punctuation",
            "Symbol",
            "Separator",
            "Other",
        ] {
            assert!(is_runtime_category(name), "{name}");
            assert!(
                (0..=0x2FFF_u32)
                    .filter_map(char::from_u32)
                    .any(|c| regexity::_private::helpers::in_unicode_category(name, c)),
                "{name} is admitted but the runtime never matches it"
            );
        }
    }

    /// A name that neither a build-time table nor the runtime's own lookup
    /// knows would compile into a class that can never match, so the parser
    /// rejects it — which it can only do if this predicate declines it.
    #[test]
    fn unresolvable_names_are_not_runtime_categories() {
        for name in [
            "Alphabetc",
            "IsDeseret",
            "Bogus=Latin",
            "Qq",
            // A near-miss on a UCD long alias; the alias itself resolves.
            "Uppercase_Letters",
            "Q",
            // The runtime matches property names exactly, so a loosely spelled
            // alias it would not answer must not be admitted here either.
            "alphabetic",
            "whitespace",
        ] {
            assert!(!is_runtime_category(name), "{name}");
        }
    }

    /// A `key=value` whose key this module does not own is not a missing table,
    /// it is an unrecognized property; reporting a feature would send the caller
    /// after tables that would not help.
    #[test]
    fn an_unknown_key_needs_no_feature() {
        assert_eq!(required_feature("Bogus=Latin"), None);
    }

    #[test]
    fn required_feature_declines_names_it_cannot_attribute() {
        // A name this build already resolves, and a runtime category, need nothing.
        assert_eq!(required_feature("Lu"), None);
        // A `key=value` form names its own category, so an enabled category yields
        // `None` and a disabled one names exactly that feature.
        assert_eq!(
            required_feature("age=1.1"),
            cfg!(not(feature = "unicode-age")).then_some("unicode-age")
        );
        assert_eq!(
            required_feature("script=Greek"),
            cfg!(not(feature = "unicode-script")).then_some("unicode-script")
        );
        // A bare name that no enabled table resolves is attributed by elimination:
        // to the one disabled category if exactly one is off, and otherwise either
        // to the umbrella (both off) or to the caller (both on).
        let expected = match (
            cfg!(feature = "unicode-bool"),
            cfg!(feature = "unicode-script"),
        ) {
            (true, true) => None,
            (true, false) => Some("unicode-script"),
            (false, true) => Some("unicode-bool"),
            (false, false) => Some("unicode-properties"),
        };
        assert_eq!(required_feature("NoSuchPropertyName"), expected);
    }
}
