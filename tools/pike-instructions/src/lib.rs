#![allow(dead_code, reason = "reuse the exact original benchmark source contract")]

#[path = "../../../crates/regexity/benches/pike_count_attribution.rs"]
mod original;

use serde::Deserialize;
use std::{env, fs, hint::black_box};

#[derive(Clone, Deserialize)]
pub struct Cell {
    pub family: String,
    pub bytes: usize,
    pub regime: String,
}

pub struct Input {
    text: String,
    reference: regex::Regex,
    count: fn(&str) -> usize,
}

pub fn setup(slot: usize, variant: &str) -> &'static Input {
    let path = env::var("PIKE_BATCH").expect("PIKE_BATCH names a batch JSON file");
    let cells: Vec<Cell> = serde_json::from_str(&fs::read_to_string(path).expect("read batch"))
        .expect("decode batch");
    let cell = &cells[slot % cells.len()];
    let (text, pattern) = original::native_input(&cell.family, cell.bytes, &cell.regime);
    let reference = regex::Regex::new(pattern).expect("compile current regex oracle");
    let count = original::native_function(&cell.family, variant);
    let input = Input { text, reference, count };
    let actual = input.run();
    let expected = input.run_reference();
    eprintln!("PIKE_PARITY slot={slot} variant={variant} actual={actual} expected={expected}");
    assert_eq!(actual, expected, "native public Count parity");
    input.run();
    input.run_reference();
    Box::leak(Box::new(input))
}

impl Input {
    #[inline(never)]
    pub fn run(&self) -> usize {
        (self.count)(black_box(self.text.as_str()))
    }

    #[inline(never)]
    pub fn run_reference(&self) -> usize {
        self.reference.find_iter(black_box(self.text.as_str())).count()
    }
}

pub fn plan(family: &str, variant: &str) -> Result<String, String> {
    original::native_plan(family, variant)
}

pub fn input(cell: &Cell) -> (String, &'static str) {
    original::native_input(&cell.family, cell.bytes, &cell.regime)
}
