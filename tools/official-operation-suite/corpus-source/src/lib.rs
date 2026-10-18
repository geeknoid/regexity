#![allow(dead_code, unused_imports)]
include!(concat!(env!("OUT_DIR"), "/resolver.rs"));

pub struct Selected {
    pub name: &'static str,
    pub pattern: String,
    pub input: Vec<u8>,
    pub unicode: bool,
    pub case_insensitive: bool,
    pub model: &'static str,
    pub tokens: String,
}

pub fn selected(index: usize) -> Selected {
    let case = CASES.get(index).expect("original curated case");
    let pattern = resolve_pattern(&case.pattern);
    let tokens = RegexBuilder::new("SelectedCorpus", &pattern)
        .bytes(!case.unicode)
        .unicode(case.unicode)
        .case_insensitive(case.case_insensitive)
        .build()
        .expect("actual selected native codegen");
    Selected {
        name: case.name,
        input: resolve_haystack(&case.haystack),
        pattern,
        unicode: case.unicode,
        case_insensitive: case.case_insensitive,
        model: case.model.as_rust(),
        tokens: tokens.to_string(),
    }
}
