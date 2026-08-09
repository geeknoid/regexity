use super::Substring;
use alloc::boxed::Box;
use alloc::vec::Vec;
/// One fixed-literal record parsed backward from its final literal.
#[doc(hidden)]
#[derive(Debug)]
pub struct ReverseLiteralRecord {
    literals: Vec<Box<[u8]>>,
    whitespace_mins: Vec<usize>,
    terminal: Substring,
}

impl ReverseLiteralRecord {
    /// Build a reverse record from ordered literals and intervening whitespace minima.
    #[must_use]
    pub fn new(literals: &'static [&'static [u8]], whitespace_mins: &[usize]) -> Self {
        assert!(!literals.is_empty() && whitespace_mins.len() + 1 == literals.len());
        Self {
            literals: literals.iter().map(|literal| Box::from(*literal)).collect(),
            whitespace_mins: whitespace_mins.to_vec(),
            terminal: Substring::new(literals[literals.len() - 1]),
        }
    }
}

/// Count fixed-literal records by scanning their terminal literals and parsing backward.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_reverse_literal_records(
    bytes: &[u8],
    records: &[ReverseLiteralRecord],
    whitespace: fn(char) -> bool,
) -> usize {
    fn next(
        bytes: &[u8],
        record: &ReverseLiteralRecord,
        mut from: usize,
        whitespace: fn(char) -> bool,
    ) -> Option<(usize, usize)> {
        while let Some(anchor) = record.terminal.find(bytes, from) {
            let end = anchor + record.literals.last()?.len();
            let mut position = anchor;
            let mut valid = true;
            for index in (0..record.literals.len() - 1).rev() {
                let mut spaces = 0;
                while position > 0 {
                    let previous = crate::helpers::prev_char_boundary(bytes, position);
                    let (character, _) = crate::helpers::decode_char(bytes, previous);
                    if !whitespace(character) {
                        break;
                    }
                    position = previous;
                    spaces += 1;
                }
                let literal = &record.literals[index];
                if spaces < record.whitespace_mins[index]
                    || position < literal.len()
                    || bytes[position - literal.len()..position] != **literal
                {
                    valid = false;
                    break;
                }
                position -= literal.len();
            }
            if valid {
                return Some((position, end));
            }
            from = anchor + 1;
        }
        None
    }

    let mut count = 0;
    let mut from = 0;
    while from < bytes.len() {
        let Some((_, end, _)) = records
            .iter()
            .enumerate()
            .filter_map(|(priority, record)| {
                next(bytes, record, from, whitespace).map(|(start, end)| (start, end, priority))
            })
            .min_by_key(|&(start, _, priority)| (start, priority))
        else {
            break;
        };
        count += 1;
        from = end;
    }
    count
}
