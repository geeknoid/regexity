//! Character-class model unit tests.

use super::folding::*;
use super::membership::*;
use super::*;

#[test]
fn xor_width_bounds_cover_both_operands_without_widening_shrink_only_ops() {
    for (left, right, width) in [
        ('a', '\u{10000}', 4),
        ('\u{10000}', 'a', 4),
        ('a', '\u{100}', 2),
        ('\u{100}', 'a', 2),
        ('a', 'b', 1),
        ('\u{10000}', '\u{10001}', 4),
    ] {
        let mut class = CharClass::single(left);
        class
            .ops
            .push((SetOp::SymmetricDifference, CharClass::single(right)));
        assert!(class.contains(left));
        assert!(class.contains(right));
        assert_eq!(class.max_char_bytes(), width);
    }
    for op in [SetOp::Intersection, SetOp::Difference] {
        let mut class = CharClass::single('a');
        class.ops.push((op, CharClass::single('\u{10000}')));
        assert_eq!(class.max_char_bytes(), 1);
        assert!(!class.contains('\u{10000}'));
    }
    let mut nested = CharClass::single('a');
    nested
        .ops
        .push((SetOp::Intersection, CharClass::single('b')));
    nested
        .ops
        .push((SetOp::SymmetricDifference, CharClass::single('\u{10000}')));
    assert!(nested.contains('\u{10000}'));
    assert_eq!(nested.max_char_bytes(), 4);
}

#[test]
fn duplicate_singleton_exact_scalar_and_nested_union() {
    for scalar in ['a', '\0', '\u{e9}', '\u{3c3}', '\u{1f980}', char::MAX] {
        for copies in [2, 3, 32] {
            let mut class = CharClass::empty();
            for _ in 0..copies {
                class.push_char(scalar);
            }
            assert_eq!(class.as_single_char(), Some(scalar));
        }
        let mut nested = CharClass::single(scalar);
        nested.union_with(CharClass::single(scalar));
        nested.union_with(nested.clone());
        assert_eq!(nested.as_single_char(), Some(scalar));
    }
}

#[test]
fn duplicate_singleton_distinct_scalars_are_not_literals() {
    for (left, right) in [
        ('a', 'b'),
        ('a', 'A'),
        ('\u{3c3}', '\u{3c2}'),
        ('\0', '\u{1}'),
        ('\u{10fffe}', char::MAX),
    ] {
        for scalars in [[left, left, right], [right, left, left]] {
            let mut class = CharClass::empty();
            for scalar in scalars {
                class.push_char(scalar);
            }
            assert_eq!(class.as_single_char(), None);
        }
    }
}

#[test]
fn duplicate_singleton_ranges_builtins_and_empty_are_rejected() {
    assert_eq!(CharClass::empty().as_single_char(), None);
    for item in [
        ClassItem::Range('a', 'z'),
        ClassItem::Range('z', 'a'),
        ClassItem::Builtin(Builtin::AsciiDigit),
        ClassItem::Builtin(Builtin::CharRanges(std::rc::Rc::from([('a', 'a')]))),
    ] {
        for first in [false, true] {
            let mut class = CharClass::single('a');
            class.push_char('a');
            if first {
                class.items.insert(0, item.clone());
            } else {
                class.items.push(item.clone());
            }
            assert_eq!(class.as_single_char(), None);
        }
    }
}

#[test]
fn duplicate_singleton_negation_and_all_set_ops_are_rejected() {
    let mut class = CharClass::single('a');
    class.push_char('a');
    let mut negated = class.clone();
    negated.negated = true;
    assert_eq!(negated.as_single_char(), None);
    for op in [
        SetOp::Union,
        SetOp::Intersection,
        SetOp::Difference,
        SetOp::SymmetricDifference,
    ] {
        for rhs in [CharClass::empty(), CharClass::single('a')] {
            let mut with_op = class.clone();
            with_op.ops.push((op, rhs));
            assert_eq!(with_op.as_single_char(), None);
        }
    }
}

#[test]
fn duplicate_singleton_folded_letters_are_not_literals() {
    for (ascii, lower, upper) in [
        (true, 'a', 'A'),
        (false, 'a', 'A'),
        (false, '\u{3c3}', '\u{3a3}'),
        (false, '\u{10428}', '\u{10400}'),
    ] {
        let mut class = CharClass::single(lower);
        class.push_char(lower);
        class.fold_case(ascii);
        assert!(class.contains(lower));
        assert!(class.contains(upper));
        assert_eq!(class.as_single_char(), None);
    }
}

#[test]
fn duplicate_singleton_folded_uncased_scalars_remain_literals() {
    for ascii in [false, true] {
        for scalar in ['\0', '7', '_', '\u{1f980}', char::MAX] {
            let mut class = CharClass::single(scalar);
            class.push_char(scalar);
            class.fold_case(ascii);
            assert_eq!(class.as_single_char(), Some(scalar));
        }
    }
}

#[test]
fn single_and_as_single_char() {
    let c = CharClass::single('q');
    assert!(!c.negated);
    assert_eq!(c.as_single_char(), Some('q'));
    // Empty / negated / multi-item / subtraction / wide-range all give None.
    assert_eq!(CharClass::empty().as_single_char(), None);
    let mut neg = CharClass::single('q');
    neg.negated = true;
    assert_eq!(neg.as_single_char(), None);
    let mut two = CharClass::single('a');
    two.push_char('b');
    assert_eq!(two.as_single_char(), None);
    let mut sub = CharClass::single('a');
    sub.ops.push((SetOp::Difference, CharClass::single('a')));
    assert_eq!(sub.as_single_char(), None);
    let mut range = CharClass::empty();
    range.push_range('a', 'z');
    assert_eq!(range.as_single_char(), None);
}

#[test]
fn contains_base_negation_and_subtraction() {
    let mut base = CharClass::empty();
    base.push_range('a', 'z');
    assert!(base.contains('m'));
    assert!(!base.contains('A'));
    // Negation flips membership.
    let mut neg = CharClass::empty();
    neg.push_range('a', 'z');
    neg.negated = true;
    assert!(!neg.contains('m'));
    assert!(neg.contains('A'));
    // Subtraction removes members: [a-z-[aeiou]].
    let mut sub_base = CharClass::empty();
    sub_base.push_range('a', 'z');
    let mut vowels = CharClass::empty();
    for v in ['a', 'e', 'i', 'o', 'u'] {
        vowels.push_char(v);
    }
    sub_base.ops.push((SetOp::Difference, vowels));
    assert!(sub_base.contains('b'));
    assert!(!sub_base.contains('a'));
}

#[test]
fn any_constructors() {
    // dot_all: matches everything including newlines.
    let all = CharClass::any(true, false, '\n', &[]);
    assert!(all.contains('\n'));
    assert!(all.contains('x'));
    // default: excludes the line terminator only.
    let dot = CharClass::any(false, false, '\n', &[]);
    assert!(!dot.contains('\n'));
    assert!(dot.contains('x'));
    assert!(dot.contains('\r'));
    // crlf: excludes both \r and \n.
    let crlf = CharClass::any(false, true, '\n', &[]);
    assert!(!crlf.contains('\n'));
    assert!(!crlf.contains('\r'));
    assert!(crlf.contains('x'));
}

#[test]
fn push_builtin_and_item_contains() {
    let mut c = CharClass::empty();
    c.push_builtin(Builtin::AsciiDigit);
    assert!(c.contains('7'));
    assert!(!c.contains('a'));
    assert!(item_contains(&ClassItem::Range('a', 'c'), 'b'));
    assert!(!item_contains(&ClassItem::Range('a', 'c'), 'z'));
    assert!(item_contains(&ClassItem::Builtin(Builtin::AsciiWord), '_'));
    // `CharClass::builtin` wraps a single built-in (not a default/empty class).
    assert!(CharClass::builtin(Builtin::AsciiDigit).contains('5'));
    assert!(!CharClass::builtin(Builtin::AsciiDigit).contains('a'));
}

#[test]
fn fold_case_folds_builtins() {
    // A `\p{..}` category folds to a runtime case closure, positive form.
    let mut lu = CharClass::builtin(Builtin::UnicodeCategory("Lu".into()));
    lu.fold_case(false);
    assert!(lu.contains('A'));
    assert!(
        lu.contains('a'),
        "(?i)\\p{{Lu}} must match a lowercase letter"
    );

    // The negated form folds *then* negates: `a` is in the closure of `Lu`,
    // so `(?i)\P{Lu}` must reject it (and not merely test `!is_uppercase`).
    let mut not_lu = CharClass::builtin(Builtin::NotUnicodeCategory("Lu".into()));
    not_lu.fold_case(false);
    assert!(!not_lu.contains('a'), "(?i)\\P{{Lu}} must not match 'a'");
    assert!(!not_lu.contains('A'));
    assert!(not_lu.contains('1'));

    // A small explicit range set (POSIX `[[:upper:]]`) is expanded in place,
    // so it stays a plain range test with no runtime closure.
    let mut upper = CharClass::builtin(Builtin::CharRanges(std::rc::Rc::from([('A', 'Z')])));
    upper.fold_case(false);
    assert!(upper.contains('a'));
    assert!(upper.contains('A'));
    assert!(!upper.contains('1'));
    assert!(matches!(
        upper.items.as_slice(),
        [ClassItem::Builtin(Builtin::CharRanges(_))]
    ));

    // `[[:^upper:]]` likewise folds before negating.
    let mut not_upper = CharClass::builtin(Builtin::NotCharRanges(std::rc::Rc::from([('A', 'Z')])));
    not_upper.fold_case(false);
    assert!(!not_upper.contains('a'));
    assert!(!not_upper.contains('A'));
    assert!(not_upper.contains('1'));

    // Built-ins already closed under case mapping are left untouched.
    for b in [
        Builtin::Word,
        Builtin::Digit,
        Builtin::Space,
        Builtin::NotWord,
    ] {
        let mut cc = CharClass::builtin(b.clone());
        cc.fold_case(false);
        assert_eq!(cc.items, vec![ClassItem::Builtin(b)]);
    }
}

#[test]
fn fold_case_ascii_and_unicode() {
    let mut a = CharClass::single('a');
    a.fold_case(true);
    assert!(a.contains('A'));
    assert!(a.contains('a'));
    // Unicode folding of a non-ASCII letter.
    let mut g = CharClass::single('σ');
    g.fold_case(false);
    assert!(g.contains('Σ'));
    // A single high-code-point letter still folds (its `hi - lo` width is 0,
    // well under the 0x1000 cap).
    let mut glag = CharClass::single('Ⰰ'); // U+2C00, lowercases to U+2C30.
    glag.fold_case(false);
    assert!(glag.contains('ⰰ'));
    // A range wider than the 0x1000 cap is too wide to expand one code point at
    // a time, so it becomes a runtime `CaseFolded` closure instead. It must
    // still fold: 'a' is in the range, so its variant 'A' has to match even
    // though 'A' lies below the range's lower bound. Dropping the folding here
    // was a false negative (COR5).
    let mut wide = CharClass::empty();
    wide.push_range('a', '\u{3000}');
    wide.fold_case(false);
    assert!(wide.contains('A'));
    // The unfolded members of the range still match, since `case_variants`
    // includes the character itself.
    assert!(wide.contains('a'));
    assert!(wide.contains('\u{2000}'));
    // A character outside the range with no variant inside it still does not.
    assert!(!wide.contains('\u{4000}'));
}

#[test]
fn builtin_contains_all_variants() {
    let arabic_five = '\u{0665}'; // Arabic-Indic digit five (a Unicode Nd).
    assert!(builtin_contains(&Builtin::Digit, '5'));
    assert!(builtin_contains(&Builtin::Digit, arabic_five));
    assert!(!builtin_contains(&Builtin::Digit, 'a'));
    // A non-ASCII, non-numeric letter is not a digit.
    assert!(!builtin_contains(&Builtin::Digit, 'λ'));
    assert!(builtin_contains(&Builtin::NotDigit, 'a'));
    assert!(!builtin_contains(&Builtin::NotDigit, '5'));

    assert!(builtin_contains(&Builtin::Word, '_'));
    assert!(builtin_contains(&Builtin::Word, 'A'));
    assert!(builtin_contains(&Builtin::Word, '\u{200D}'));
    assert!(!builtin_contains(&Builtin::Word, ' '));
    assert!(builtin_contains(&Builtin::NotWord, ' '));

    assert!(builtin_contains(&Builtin::Space, ' '));
    assert!(builtin_contains(&Builtin::Space, '\t'));
    assert!(!builtin_contains(&Builtin::Space, 'a'));
    assert!(builtin_contains(&Builtin::NotSpace, 'a'));

    assert!(builtin_contains(&Builtin::AsciiDigit, '5'));
    assert!(!builtin_contains(&Builtin::AsciiDigit, arabic_five));
    assert!(builtin_contains(&Builtin::AsciiNotDigit, 'a'));
    assert!(builtin_contains(&Builtin::AsciiWord, 'z'));
    assert!(builtin_contains(&Builtin::AsciiWord, '_'));
    assert!(!builtin_contains(&Builtin::AsciiWord, '-'));
    assert!(builtin_contains(&Builtin::AsciiNotWord, '-'));
    assert!(builtin_contains(&Builtin::AsciiSpace, '\n'));
    assert!(builtin_contains(&Builtin::AsciiSpace, '\u{0B}'));
    assert!(!builtin_contains(&Builtin::AsciiSpace, 'a'));
    assert!(builtin_contains(&Builtin::AsciiNotSpace, 'a'));

    assert!(builtin_contains(&Builtin::UnicodeCategory("L".into()), 'a'));
    assert!(!builtin_contains(
        &Builtin::UnicodeCategory("L".into()),
        '5'
    ));
    assert!(builtin_contains(
        &Builtin::NotUnicodeCategory("L".into()),
        '5'
    ));

    let ranges: std::rc::Rc<[(char, char)]> = std::rc::Rc::from([('a', 'c'), ('x', 'z')]);
    assert!(builtin_contains(
        &Builtin::CharRanges(std::rc::Rc::clone(&ranges)),
        'b'
    ));
    assert!(builtin_contains(
        &Builtin::CharRanges(std::rc::Rc::clone(&ranges)),
        'y'
    ));
    assert!(!builtin_contains(
        &Builtin::CharRanges(std::rc::Rc::clone(&ranges)),
        'm'
    ));
    assert!(builtin_contains(&Builtin::NotCharRanges(ranges), 'm'));
}

#[test]
fn unicode_predicates() {
    assert!(is_unicode_nd('\u{0665}'));
    assert!(is_unicode_nd('5'));
    assert!(!is_unicode_nd('a'));
    // A non-ASCII, non-numeric letter is not a decimal digit.
    assert!(!is_unicode_nd('λ'));

    assert!(is_word_char('_'));
    assert!(is_word_char('Q'));
    assert!(is_word_char('\u{200C}'));
    assert!(!is_word_char(' '));

    assert!(is_space_char(' '));
    assert!(is_space_char('\u{00A0}'));
    assert!(!is_space_char('a'));
}

#[test]
fn unicode_category_and_boolean_property() {
    assert!(unicode_category_contains("L", 'a'));
    assert!(unicode_category_contains("Letter", 'a'));
    assert!(unicode_category_contains("Lu", 'A'));
    assert!(!unicode_category_contains("Lu", 'a'));
    assert!(unicode_category_contains("Ll", 'a'));
    assert!(unicode_category_contains("N", '5'));
    assert!(unicode_category_contains("P", '!'));
    assert!(unicode_category_contains("Z", ' '));
    assert!(unicode_category_contains("Zs", ' '));
    assert!(unicode_category_contains("Separator", ' '));
    assert!(!unicode_category_contains("Z", 'a'));
    assert!(unicode_category_contains("C", '\u{0007}'));
    assert!(!unicode_category_contains("Nope", 'a'));
    // Boolean property names take precedence via `boolean_property`.
    assert!(unicode_category_contains("Alphabetic", 'a'));

    assert_eq!(boolean_property("Alphabetic", 'a'), Some(true));
    assert_eq!(boolean_property("Upper", 'A'), Some(true));
    assert_eq!(boolean_property("Upper", 'a'), Some(false));
    assert_eq!(boolean_property("AHex", 'f'), Some(true));
    assert_eq!(boolean_property("White_Space", ' '), Some(true));
    assert_eq!(boolean_property("Alnum", '5'), Some(true));
    assert_eq!(boolean_property("Lower", 'a'), Some(true));
    assert_eq!(boolean_property("Unknown", 'a'), None);
}

#[test]
fn case_variant_helpers() {
    let mut v: Vec<_> = case_variants('a').collect();
    v.sort_unstable();
    assert_eq!(v, vec!['A', 'a']);
    assert_eq!(case_variants('5').collect::<Vec<_>>(), vec!['5']);

    assert_eq!(ascii_case_variants('a').collect::<Vec<_>>(), vec!['a', 'A']);
    assert_eq!(ascii_case_variants('Z').collect::<Vec<_>>(), vec!['Z', 'z']);
    assert_eq!(ascii_case_variants('5').collect::<Vec<_>>(), vec!['5']);
    assert_eq!(ascii_case_variants('é').collect::<Vec<_>>(), vec!['é']);
}

#[test]
fn case_variants_preserve_orbits_and_single_character_mappings() {
    for c in [
        'ǲ',
        'ß',
        'İ',
        'ﬃ',
        '\u{212A}',
        'ẞ',
        'ς',
        'Σ',
        'é',
        'É',
        '\0',
        char::MAX,
    ] {
        let expected = if let Some(orbit) = crate::case_fold::exceptional_fold_orbit(c) {
            orbit.to_vec()
        } else {
            let mut expected = vec![c];
            for mapped in [
                c.to_uppercase().collect::<Vec<_>>(),
                c.to_lowercase().collect(),
            ] {
                if let [variant] = mapped.as_slice()
                    && *variant != c
                {
                    expected.push(*variant);
                }
            }
            expected
        };
        assert_eq!(case_variants(c).collect::<Vec<_>>(), expected, "{c:?}");
    }
}

#[test]
fn fold_runs_match_case_variants_for_all_unicode_scalars() {
    for cp in 0u32..=0x0010_FFFF {
        let Some(c) = char::from_u32(cp) else {
            continue;
        };
        let mut expected: Vec<char> = case_variants(c).filter(|&v| v != c).collect();
        expected.sort_unstable();
        expected.dedup();

        let mut actual_ranges = Vec::new();
        super::folding::push_folded_variants(c, c, false, &mut actual_ranges);
        let mut actual: Vec<char> = actual_ranges
            .into_iter()
            .flat_map(|(lo, hi)| lo..=hi)
            .filter(|&v| v != c)
            .collect();
        actual.sort_unstable();
        actual.dedup();

        assert_eq!(actual, expected, "mismatch at U+{cp:04X} ({c:?})");
    }

    // Check multi-character ranges spanning alternating blocks, delta runs, and
    // exceptional orbits against brute-force per-scalar folding.
    for (lo, hi) in [
        ('A', 'Z'),
        ('a', 'z'),
        ('\u{0040}', '\u{0080}'),
        ('\u{0100}', '\u{017F}'),
        ('\u{0101}', '\u{017E}'),
        ('\u{0100}', '\u{0700}'),
        ('\u{0370}', '\u{04FF}'),
        ('\u{1F80}', '\u{1FFF}'),
        ('\u{2100}', '\u{214F}'),
    ] {
        for ascii in [false, true] {
            let mut expected = vec![(lo, hi)];
            for c in lo..=hi {
                let variants = if ascii {
                    ascii_case_variants(c)
                } else {
                    case_variants(c)
                };
                for v in variants {
                    if v != c {
                        expected.push((v, v));
                    }
                }
            }
            let expected = super::folding::normalize_ranges(expected);

            let mut actual = vec![(lo, hi)];
            super::folding::extend_folded_ranges(&mut actual, ascii);
            let actual = super::folding::normalize_ranges(actual);
            assert_eq!(actual, expected, "range {lo:?}..={hi:?} ascii={ascii}");
        }
    }
}

#[test]
fn ascii_mask_matches_contains_for_all_builtins_and_ops() {
    let check = |class: &CharClass, label: &str| {
        let expected = (0u8..0x80).fold(0u128, |m, b| {
            if class.contains(b as char) {
                m | (1u128 << b)
            } else {
                m
            }
        });
        assert_eq!(class.ascii_mask(), expected, "{label}");
    };
    let builtins = [
        Builtin::Digit,
        Builtin::NotDigit,
        Builtin::Word,
        Builtin::NotWord,
        Builtin::Space,
        Builtin::NotSpace,
        Builtin::AsciiDigit,
        Builtin::AsciiNotDigit,
        Builtin::AsciiWord,
        Builtin::AsciiNotWord,
        Builtin::PythonWord,
        Builtin::PythonNotWord,
        Builtin::PythonSpace,
        Builtin::PythonNotSpace,
        Builtin::DotNetWord,
        Builtin::DotNetNotWord,
        Builtin::AsciiSpace,
        Builtin::AsciiNotSpace,
        Builtin::UnicodeCategory("Lu".into()),
        Builtin::NotUnicodeCategory("Lu".into()),
        Builtin::CategoryMask(1 << 0),
        Builtin::NotCategoryMask(1 << 0),
        Builtin::CharRanges(std::rc::Rc::from([
            ('0', '5'),
            ('A', 'C'),
            ('\u{017F}', '\u{017F}'),
        ])),
        Builtin::NotCharRanges(std::rc::Rc::from([('0', '5'), ('\u{212A}', '\u{212A}')])),
        Builtin::CaseFolded {
            inner: Box::new(Builtin::CharRanges(std::rc::Rc::from([
                ('\u{017F}', '\u{017F}'),
                ('\u{212A}', '\u{212A}'),
            ]))),
            ascii: false,
            negated: false,
        },
        Builtin::CaseFolded {
            inner: Box::new(Builtin::CharRanges(std::rc::Rc::from([
                ('a', 'c'),
                ('\u{017F}', '\u{017F}'),
            ]))),
            ascii: true,
            negated: true,
        },
    ];
    for (idx, b) in builtins.into_iter().enumerate() {
        let mut c = CharClass::builtin(b);
        check(&c, &format!("builtin[{idx}]"));
        c.negated = true;
        check(&c, &format!("negated builtin[{idx}]"));
    }
    let mut lhs = CharClass::empty();
    lhs.push_range('a', 'm');
    let mut rhs = CharClass::empty();
    rhs.push_range('g', 'z');
    for op in [
        SetOp::Union,
        SetOp::Intersection,
        SetOp::Difference,
        SetOp::SymmetricDifference,
    ] {
        let mut combined = lhs.clone();
        combined.ops.push((op, rhs.clone()));
        check(&combined, &format!("op {op:?}"));
        combined.negated = true;
        check(&combined, &format!("negated op {op:?}"));
    }
}

#[test]
fn any_adds_the_configured_terminator_to_a_multi_terminator_dialect() {
    // A dialect with its own terminator set excludes all of them; the
    // configured terminator is added only when it is not already one.
    let js = &['\n', '\r', '\u{2028}', '\u{2029}'];
    let with_extra = CharClass::any(false, false, '\0', js);
    assert!(with_extra.negated);
    assert_eq!(with_extra.items.len(), js.len() + 1);
    assert!(with_extra.items.contains(&ClassItem::Range('\0', '\0')));

    let already_present = CharClass::any(false, false, '\n', js);
    assert_eq!(already_present.items.len(), js.len());
}

#[test]
fn fold_case_expands_ranges_and_recurses_into_set_operands() {
    // ASCII folding only touches ASCII letters.
    let mut ascii = CharClass {
        negated: false,
        items: vec![ClassItem::Range('a', 'c')],
        ops: Vec::new(),
    };
    ascii.fold_case(true);
    assert!(ascii.contains('B'));
    assert!(!ascii.contains('D'));

    // Unicode folding adds the non-ASCII variants too.
    let mut uni = CharClass {
        negated: false,
        items: vec![ClassItem::Range('\u{00E0}', '\u{00E1}')],
        ops: Vec::new(),
    };
    uni.fold_case(false);
    assert!(uni.contains('\u{00C0}'));

    // A set operation's right-hand operand is folded as well.
    let mut with_op = CharClass {
        negated: false,
        items: vec![ClassItem::Builtin(Builtin::Word)],
        ops: vec![(
            SetOp::Intersection,
            CharClass {
                negated: false,
                items: vec![ClassItem::Range('a', 'c')],
                ops: Vec::new(),
            },
        )],
    };
    with_op.fold_case(true);
    assert!(with_op.contains('B'));
    assert!(!with_op.contains('D'));
}

#[test]
fn folding_an_already_folded_builtin_is_a_no_op() {
    // Folding is idempotent, so the second pass reports nothing to change.
    let once = fold_builtin(&Builtin::UnicodeCategory("Lu".to_string()), false)
        .expect("a category folds to a runtime fold test");
    assert!(matches!(once, Builtin::CaseFolded { .. }));
    assert_eq!(fold_builtin(&once, true), None);
}

#[test]
fn folded_ranges_expands_small_sets_and_defers_large_ones() {
    // A small range is expanded to literal ranges, so membership is decided at
    // compile time without a runtime closure.
    let small = folded_ranges(&[('a', 'c')], true, false);
    assert!(matches!(small, Builtin::CharRanges(_)));
    assert!(builtin_contains(&small, 'B'));

    // Negating wraps the expansion rather than the input.
    let negated = folded_ranges(&[('a', 'c')], true, true);
    assert!(matches!(negated, Builtin::NotCharRanges(_)));
    assert!(!builtin_contains(&negated, 'B'));

    // Too large to expand: deferred to a runtime fold test instead.
    let large = folded_ranges(&[('\u{0}', '\u{FFFF}')], false, false);
    assert!(matches!(large, Builtin::CaseFolded { .. }));
    assert!(builtin_contains(&large, 'a'));

    // A range spanning the surrogate block skips the unencodable code points
    // rather than failing.
    let across_surrogates = folded_ranges(&[('\u{D7F0}', '\u{E000}')], false, false);
    assert!(builtin_contains(&across_surrogates, '\u{D7F0}'));
    assert!(!builtin_contains(&across_surrogates, 'a'));
}

#[test]
fn builtin_contains_covers_the_python_negations_and_ascii_folding() {
    assert!(builtin_contains(&Builtin::PythonNotWord, '-'));
    assert!(!builtin_contains(&Builtin::PythonNotWord, 'a'));
    assert!(builtin_contains(&Builtin::PythonNotSpace, 'a'));
    assert!(!builtin_contains(&Builtin::PythonNotSpace, ' '));

    // `CaseFolded` with `ascii` set folds through the ASCII variants only.
    let folded = Builtin::CaseFolded {
        inner: Box::new(Builtin::CharRanges(std::rc::Rc::from([('a', 'c')]))),
        ascii: true,
        negated: false,
    };
    assert!(builtin_contains(&folded, 'B'));
    assert!(!builtin_contains(&folded, 'D'));
}

/// Compile-time and match-time Unicode membership are answered by four separate
/// data sources, and codegen is only sound where the ones it trusts agree. These
/// tests pin each agreement that a consumer actually relies on, so a drift in any
/// one source fails here rather than in a generated matcher.
///
/// The window used to be narrower than "everything agrees", because the
/// non-ASCII half of [`unicode_category_contains`] was an approximation and
/// every consumer had to be gated to reject the classes it applied to. It is
/// not narrow any more: the two sides share one module, and these tests run
/// over every scalar value rather than a sample, which is what lets those gates
/// be widened instead of merely trusted.
mod runtime_agreement {
    use super::super::membership::{boolean_property, unicode_category_contains};
    use crate::unicode::categories::{category_mask, category_membership_exact};

    /// Every two-letter general-category code, in the crate's own bit order.
    const CODES: &[&str] = &[
        "Lu", "Ll", "Lt", "Lm", "Lo", "Mn", "Mc", "Me", "Nd", "Nl", "No", "Pc", "Pd", "Ps", "Pe",
        "Pi", "Pf", "Po", "Sm", "Sc", "Sk", "So", "Zs", "Zl", "Zp", "Cc", "Cf", "Cs", "Co", "Cn",
    ];

    const GROUPS: &[&str] = &[
        "L",
        "M",
        "N",
        "P",
        "S",
        "Z",
        "C",
        "Letter",
        "Mark",
        "Number",
        "Punctuation",
        "Symbol",
        "Separator",
        "Other",
    ];

    const BOOLEAN_PROPERTIES: &[&str] = &[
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
    ];

    /// Every scalar value, not a sample: the two sides must agree everywhere.
    ///
    /// This is the load-bearing one. Generated code for `\p{...}` tests a mask
    /// this crate resolved against the category of the character in hand, and
    /// the compiler *reasons* about the same class -- whether it is disjoint
    /// from another, whether a SIMD range covers it -- before deciding what to
    /// emit. A disagreement is therefore not a slower answer but a wrong one,
    /// and it is a disagreement about a particular character, so only asking
    /// about every character finds it.
    ///
    /// The two sides share one module, so this cannot fail by drift the way two
    /// copies could. What it still catches is the mapping either side puts in
    /// front of that module: a name resolved to the wrong mask, or a bit index
    /// that means one category here and another there.
    fn every_char() -> impl Iterator<Item = char> {
        (0u32..=0x0010_FFFF).filter_map(char::from_u32)
    }

    #[test]
    fn category_membership_matches_the_runtime_everywhere() {
        for name in CODES.iter().chain(GROUPS) {
            assert!(
                category_membership_exact(name),
                "{name} is a general category but is not declared exact"
            );
            for c in every_char() {
                assert_eq!(
                    unicode_category_contains(name, c),
                    regexity::_private::helpers::in_unicode_category(name, c),
                    "\\p{{{name}}} disagrees on {c:?} (U+{:04X})",
                    c as u32
                );
            }
        }
    }

    /// Every scalar value has exactly one general category, so exactly one of
    /// the 30 bits must answer for it.
    ///
    /// One bit is guaranteed by construction, since the shared table returns a
    /// bit *index*. What this catches is the other side: an index outside the 30
    /// assigned categories selects none, which would make `\p{...}` silently
    /// match nothing for that character rather than fail loudly.
    /// The two bit lists must agree, and only this can tell.
    ///
    /// A category's bit is written down twice: `unicode_categories::code_mask`
    /// maps a *name* to it, and `general_category::category_bit` maps the
    /// upstream *enum variant* to it. Since the compiler and the runtime now
    /// share the second one, a disagreement between the two lists makes both
    /// sides consistently wrong rather than inconsistent -- `\p{Nl}` would match
    /// nothing and `\p{Lu}` would match the Roman numerals, and every test that
    /// compares one side against the other would still pass.
    #[test]
    fn the_name_and_the_variant_resolve_to_the_same_bit() {
        for code in CODES {
            let mask = category_mask(code).unwrap_or_else(|| panic!("{code} has no mask"));
            for c in every_char() {
                let by_name = crate::general_category::in_category_mask(mask, c);
                let by_code = crate::general_category::category_code(
                    unicode_general_category::get_general_category(c),
                );
                assert_eq!(
                    by_name,
                    by_code == *code,
                    "\\p{{{code}}} and category {by_code} disagree on {c:?} (U+{:04X})",
                    c as u32
                );
            }
        }
    }

    #[test]
    fn every_char_has_exactly_one_category() {
        for c in every_char() {
            let hits = (0..CODES.len())
                .filter(|&bit| regexity::_private::helpers::in_category_mask(1u32 << bit, c))
                .count();
            assert_eq!(
                hits, 1,
                "{c:?} (U+{:04X}) matched {hits} categories",
                c as u32
            );
        }
    }

    /// The shorthand built-ins are the ones every real pattern uses, and they
    /// were the last approximation: `\w` was `is_alphanumeric`, which is neither
    /// the UTS#18 set nor the runtime's. They are now the runtime's own
    /// predicates, and this is the check that they really are.
    #[test]
    fn shorthand_builtins_match_the_runtime_everywhere() {
        use crate::char_class::Builtin;

        /// A built-in and the runtime predicate it must agree with.
        type Case = (Builtin, fn(char) -> bool);

        let cases: &[Case] = &[
            (Builtin::Digit, regexity::_private::helpers::is_digit),
            (Builtin::Word, regexity::_private::helpers::is_word_char),
            (Builtin::Space, regexity::_private::helpers::is_space),
            (
                Builtin::PythonWord,
                regexity::_private::helpers::is_word_char_python,
            ),
            (
                Builtin::PythonSpace,
                regexity::_private::helpers::is_space_python,
            ),
            (
                Builtin::DotNetWord,
                regexity::_private::helpers::is_word_char_dotnet,
            ),
        ];
        for (b, runtime) in cases {
            let negated = match b {
                Builtin::Digit => Builtin::NotDigit,
                Builtin::Word => Builtin::NotWord,
                Builtin::Space => Builtin::NotSpace,
                Builtin::PythonWord => Builtin::PythonNotWord,
                Builtin::PythonSpace => Builtin::PythonNotSpace,
                _ => Builtin::DotNetNotWord,
            };
            for c in every_char() {
                let want = runtime(c);
                assert_eq!(
                    super::super::membership::builtin_contains(b, c),
                    want,
                    "{b:?} disagrees on {c:?} (U+{:04X})",
                    c as u32
                );
                assert_eq!(
                    super::super::membership::builtin_contains(&negated, c),
                    !want,
                    "{negated:?} disagrees on {c:?} (U+{:04X})",
                    c as u32
                );
            }
        }
    }

    /// The boolean properties are `std` `char` predicates on both sides, so
    /// unlike the general categories they must agree over the *whole* scalar
    /// range, not just ASCII. This is what the "must stay in sync" comments on
    /// the two `boolean_property` tables assert; nothing enforced it before.
    #[test]
    fn boolean_properties_match_the_runtime_everywhere() {
        for name in BOOLEAN_PROPERTIES {
            assert!(
                boolean_property(name, 'a').is_some(),
                "{name} is not recognized compile-time"
            );
            assert!(
                !category_membership_exact(name),
                "{name} is a boolean property but also resolves as a general category, \
                 so which table answers it depends on the character"
            );
            for c in every_char() {
                assert_eq!(
                    unicode_category_contains(name, c),
                    regexity::_private::helpers::in_unicode_category(name, c),
                    "\\p{{{name}}} disagrees on {c:?} (U+{:04X})",
                    c as u32
                );
            }
        }
    }

    /// The witnesses that used to prove the approximation was real, now asserting
    /// it is gone.
    ///
    /// These two characters were the reason the consumer gates existed. `¡`
    /// U+00A1 is `Po`, and no `std` predicate covers Unicode punctuation, so
    /// `\p{P}` used to answer `false` for it -- the unsound direction, which
    /// would wrongly report `\p{P}*¡` disjoint and atomicize the loop. `Ⅰ`
    /// U+2160 is `Nl`, but `char::is_uppercase` is true for it, so `\p{Lu}` used
    /// to claim it.
    ///
    /// They are kept as named cases rather than left to the exhaustive test
    /// because a failure here says *which* defect came back.
    #[test]
    fn the_two_witnesses_of_the_old_approximation_now_agree() {
        let inverted_bang = '\u{00A1}';
        assert!(unicode_category_contains("P", inverted_bang));
        assert!(regexity::_private::helpers::in_unicode_category(
            "P",
            inverted_bang
        ));

        let roman_one = '\u{2160}';
        assert!(!unicode_category_contains("Lu", roman_one));
        assert!(!regexity::_private::helpers::in_unicode_category(
            "Lu", roman_one
        ));
    }

    /// The consumer gates now admit what they used to refuse, and still refuse
    /// what has not been proven.
    ///
    /// Widening a gate is the whole point of making membership exact -- an
    /// exactness proof nobody acts on buys nothing -- but it is also where the
    /// unsoundness would land if the proof were wrong. So each gate is pinned
    /// on both sides: a `\p{...}` class is trusted, and a case-folded one is
    /// not, because its members come from the fold orbits at match time and
    /// that is a different agreement from the one these tests establish.
    #[test]
    fn each_consumer_gate_trusts_an_exact_category() {
        use crate::char_class::{Builtin, CharClass};

        for name in ["P", "Lu", "Letter", "Alphabetic", "White_Space"] {
            for builtin in [
                Builtin::UnicodeCategory(name.to_string()),
                Builtin::NotUnicodeCategory(name.to_string()),
            ] {
                assert!(
                    crate::reduce::builtin_membership_exact_for(&builtin, '\u{00A1}'),
                    "disjointness still declines \\p{{{name}}}"
                );
                let cc = CharClass::builtin(builtin);
                assert!(
                    crate::emit::class_ascii_membership_exact(&cc),
                    "the range scan still declines \\p{{{name}}}"
                );
                assert!(
                    crate::emit::class_ascii_membership_reliable(&cc),
                    "the prefilter still declines \\p{{{name}}}"
                );
            }
        }

        // Not simply always true: case folding is outside the window, because
        // nothing here has established that its two halves agree.
        let folded = Builtin::CaseFolded {
            inner: Box::new(Builtin::UnicodeCategory("Lu".to_string())),
            ascii: false,
            negated: false,
        };
        assert!(!crate::reduce::builtin_membership_exact_for(&folded, 'a'));
        let cc = CharClass::builtin(folded);
        assert!(!crate::emit::class_ascii_membership_exact(&cc));
        assert!(!crate::emit::class_ascii_membership_reliable(&cc));
    }
}
