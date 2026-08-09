use super::Substring;
use alloc::boxed::Box;
use alloc::vec::Vec;
/// A keyword, whitespace, optional fixed marker, and greedy class field.
#[doc(hidden)]
#[derive(Debug)]
pub struct KeywordClassRecordSet {
    keywords: Vec<Box<str>>,
    case_insensitive: bool,
    whitespace_min: usize,
    middle: Box<[u8]>,
    middle_finder: Option<Substring>,
    class_scanner: crate::helpers::RangeScanner,
    keyword_finder: Option<crate::helpers::CiFoldedLiteralSet>,
    class_ascii_mask: u128,
}

impl KeywordClassRecordSet {
    /// Build a deterministic keyword/class record scanner.
    #[must_use]
    pub fn new(
        keywords: &[&str],
        case_insensitive: bool,
        whitespace_min: usize,
        middle: &'static [u8],
        ascii_mask: u128,
        include_high: bool,
    ) -> Self {
        let mut ranges: Vec<(u8, u8)> = Vec::new();
        let mut byte = 0u8;
        while byte < 128 {
            if (ascii_mask >> byte) & 1 == 0 {
                byte += 1;
                continue;
            }
            let start = byte;
            while byte < 127 && (ascii_mask >> (byte + 1)) & 1 != 0 {
                byte += 1;
            }
            ranges.push((start, byte));
            byte += 1;
        }
        Self {
            keywords: keywords.iter().map(|keyword| Box::from(*keyword)).collect(),
            case_insensitive,
            whitespace_min,
            middle: middle.into(),
            middle_finder: (!middle.is_empty()).then(|| Substring::new(middle)),
            class_scanner: crate::helpers::RangeScanner::new(&ranges, include_high),
            keyword_finder: (middle.is_empty() && case_insensitive)
                .then(|| crate::helpers::CiFoldedLiteralSet::new(keywords, false)),
            class_ascii_mask: ascii_mask,
        }
    }

    fn keyword_start(&self, bytes: &[u8], end: usize) -> Option<usize> {
        self.keywords.iter().find_map(|keyword| {
            if let Some(start) = end.checked_sub(keyword.len()) {
                let exact = &bytes[start..end];
                if (!self.case_insensitive && exact == keyword.as_bytes())
                    || (self.case_insensitive && exact.eq_ignore_ascii_case(keyword.as_bytes()))
                {
                    return Some(start);
                }
                if exact.is_ascii() {
                    return None;
                }
            }
            if !self.case_insensitive {
                return None;
            }
            let mut at = end;
            for expected in keyword.chars().rev() {
                if at == 0 {
                    return None;
                }
                let previous = crate::helpers::prev_char_boundary(bytes, at);
                let (actual, _) = crate::helpers::decode_char(bytes, previous);
                if !crate::helpers::backref::eq_ignore_case(actual, expected) {
                    return None;
                }
                at = previous;
            }
            Some(at)
        })
    }

    fn keyword_end(&self, bytes: &[u8], start: usize, keyword: &str) -> Option<usize> {
        let fixed_end = start.checked_add(keyword.len())?;
        if let Some(exact) = bytes.get(start..fixed_end) {
            if (!self.case_insensitive && exact == keyword.as_bytes())
                || (self.case_insensitive && exact.eq_ignore_ascii_case(keyword.as_bytes()))
            {
                return Some(fixed_end);
            }
            if exact.is_ascii() {
                return None;
            }
        }
        if !self.case_insensitive {
            return None;
        }
        let mut at = start;
        for expected in keyword.chars() {
            let (actual, width) = crate::helpers::decode_char(bytes, at);
            if !crate::helpers::backref::eq_ignore_case(actual, expected) {
                return None;
            }
            at += width;
        }
        Some(at)
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "one lowering or scanner keeps its mutually dependent grammar branches together"
)]
/// Count deterministic keyword/class records.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_keyword_class_records(
    bytes: &[u8],
    set: &KeywordClassRecordSet,
    whitespace: fn(char) -> bool,
    class: fn(char) -> bool,
    start_boundary: fn(&[u8], usize) -> bool,
    end_boundary: fn(&[u8], usize) -> bool,
) -> usize {
    let mut count = 0;
    let mut from = 0;
    if let Some(finder) = &set.keyword_finder
        && (!bytes.is_ascii()
            || bytes[..bytes.len().min(256)]
                .iter()
                .filter(|&&byte| byte < 128 && (set.class_ascii_mask >> byte) & 1 != 0)
                .take(17)
                .count()
                == 17)
    {
        while let Some((start, _)) = finder.find_for_count(bytes, from) {
            let matched_end = set.keywords.iter().find_map(|keyword| {
                let keyword_end = set.keyword_end(bytes, start, keyword)?;
                let mut field_start = keyword_end;
                let mut spaces = 0;
                while field_start < bytes.len() {
                    let (character, width) = crate::helpers::decode_char(bytes, field_start);
                    if !whitespace(character) {
                        break;
                    }
                    field_start += width;
                    spaces += 1;
                }
                if spaces < set.whitespace_min {
                    return None;
                }
                let mut end = field_start;
                while end < bytes.len() {
                    let (character, width) = crate::helpers::decode_char(bytes, end);
                    if !class(character) {
                        break;
                    }
                    end += width;
                }
                (end != field_start && start_boundary(bytes, start) && end_boundary(bytes, end))
                    .then_some(end)
            });
            if let Some(end) = matched_end {
                count += 1;
                from = end;
            } else {
                from = start + 1;
            }
        }
        return count;
    }
    loop {
        let (field_start, marker_start) = if let Some(finder) = &set.middle_finder {
            let Some(marker_start) = finder.find(bytes, from) else {
                break;
            };
            (marker_start + set.middle.len(), marker_start)
        } else {
            let Some(field_start) = set.class_scanner.find(bytes, from) else {
                break;
            };
            (field_start, field_start)
        };
        let mut end = field_start;
        let mut fields = 0;
        while end < bytes.len() {
            let (character, width) = crate::helpers::decode_char(bytes, end);
            if !class(character) {
                break;
            }
            end += width;
            fields += 1;
        }
        if fields == 0 {
            from = marker_start + 1;
            continue;
        }
        let mut keyword_end = marker_start;
        let mut spaces = 0;
        while keyword_end > 0 {
            let previous = crate::helpers::prev_char_boundary(bytes, keyword_end);
            let (character, _) = crate::helpers::decode_char(bytes, previous);
            if !whitespace(character) {
                break;
            }
            keyword_end = previous;
            spaces += 1;
        }
        let Some(start) = (spaces >= set.whitespace_min)
            .then(|| set.keyword_start(bytes, keyword_end))
            .flatten()
        else {
            from = if set.middle.is_empty() {
                end
            } else {
                marker_start + 1
            };
            continue;
        };
        if start_boundary(bytes, start) && end_boundary(bytes, end) {
            count += 1;
            from = end;
        } else {
            from = marker_start + 1;
        }
    }
    count
}
