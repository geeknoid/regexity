#![allow(
    missing_docs,
    missing_debug_implementations,
    reason = "integration tests"
)]

use regexity::{Regex, regex};

regex!(
    RussianNames,
    "Шерлок Холмс|Джон Уотсон|Ирен Адлер|инспектор Лестрейд|профессор Мориарти",
    case_insensitive
);
regex!(Overlapping, "Шер|Шерлок|ШеВ|ШеТ|ШеО|лоК", case_insensitive);

#[test]
fn folded_prefixes_preserve_nonoverlapping_priority_and_unicode_folds() {
    let inputs = [
        "ШЕРЛОК ХОЛМСджон уотсон Ирен Адлер",
        "шерлок холмс ИНСПЕКТОР ЛЕСТРЕЙД профессор мориарти",
        "Шер Шерлок Шеᲃ Шеᲄ Шеᲂ",
        "Шерлок ᲁжон уотсон",
        "Шеᲁ х ШеЯ Ше",
        "ШерлокШерШеВ",
        "",
    ];
    let names = regex::RegexBuilder::new(RussianNames.as_str())
        .case_insensitive(true)
        .build()
        .expect("test fixture must compile or produce the expected match");
    let overlap = regex::RegexBuilder::new(Overlapping.as_str())
        .case_insensitive(true)
        .build()
        .expect("test fixture must compile or produce the expected match");
    for input in inputs {
        assert_eq!(
            RussianNames.count(input),
            names.find_iter(input).count(),
            "{input:?}"
        );
        assert_eq!(
            Overlapping.count(input),
            overlap.find_iter(input).count(),
            "{input:?}"
        );
        assert_eq!(
            Overlapping.count(input),
            Overlapping.find_iter(input).count(),
            "{input:?}"
        );
    }
    assert_eq!(Overlapping.count("Шерлок"), 2);
}
