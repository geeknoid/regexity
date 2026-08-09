use crate::helpers::Substring;

/// Bytes [`find_folded_start`] searches for literals between checks for `stops`.
const CHUNK: usize = 1 << 12;

/// The most bytes a character takes in UTF-8 after its first.
const CHAR_TAIL: usize = 3;

/// The offset at or after `from` where a match of case-insensitive ASCII
/// literals may begin, when some of their letters also match a character above
/// `0x7f` that an ASCII-folding `search` cannot see.
///
/// `stops` finds those characters, which start at most `back` bytes after the
/// start of a match that holds one, and `reach` is one less than the longest
/// literal, so a literal found before a window's end lies within `reach` bytes
/// past it. Before the first stop, `search` finds every match. Near a stop,
/// `exits` finds the first byte that may begin one, or the stop itself.
#[inline]
pub fn find_folded_start(
    bytes: &[u8],
    from: usize,
    stops: &[Substring],
    back: usize,
    reach: usize,
    search: impl Fn(&[u8], usize) -> Option<usize>,
    exits: impl Fn(&[u8], usize) -> Option<usize>,
) -> Option<usize> {
    let mut at = from;
    loop {
        let end = at.saturating_add(CHUNK).min(bytes.len());
        let window = end.saturating_add(reach).min(bytes.len());
        if let Some(stop) = first_stop(stops, bytes, at, window) {
            let near = at.max(stop.saturating_sub(back));
            if let Some(hit) = search(&bytes[..stop], at).filter(|&hit| hit < near) {
                return Some(hit);
            }
            return Some(exits(&bytes[..stop], near).unwrap_or(stop));
        }
        let hit = search(&bytes[..window], at);
        if window == bytes.len() || hit.is_some_and(|hit| hit < end) {
            return hit;
        }
        at = end;
    }
}

/// The first occurrence at or after `from` of any of `stops` that starts
/// before `end`.
fn first_stop(stops: &[Substring], bytes: &[u8], from: usize, end: usize) -> Option<usize> {
    let mut first = None;
    let mut end = end;
    for stop in stops {
        let tail = end.saturating_add(CHAR_TAIL).min(bytes.len());
        if let Some(at) = stop.find(&bytes[..tail], from).filter(|&at| at < end) {
            first = Some(at);
            end = at;
        }
    }
    first
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::helpers::CiSubstring;

    fn first_start(haystack: &str, literal: &str) -> Option<usize> {
        let stops = [
            Substring::new("\u{17f}".as_bytes()),
            Substring::new("\u{212a}".as_bytes()),
        ];
        let lower = literal.to_ascii_lowercase();
        let first = lower.as_bytes()[0];
        let searcher = CiSubstring::new(literal);
        find_folded_start(
            haystack.as_bytes(),
            0,
            &stops,
            literal.len() - 1,
            literal.len() - 1,
            |bytes, from| searcher.find(bytes, from),
            |bytes, from| {
                bytes[from..]
                    .iter()
                    .position(|byte| byte.to_ascii_lowercase() == first || *byte >= 0x80)
                    .map(|offset| from + offset)
            },
        )
    }

    #[test]
    fn a_folded_literal_is_found_in_ascii_text() {
        let haystack = format!("{}xx PassWord", "a".repeat(9000));
        assert_eq!(first_start(&haystack, "password"), Some(9003));
        assert_eq!(first_start(&"a".repeat(9000), "password"), None);
    }

    #[test]
    fn a_literal_straddling_a_window_end_is_found() {
        let haystack = format!("{}secret", "a".repeat(CHUNK - 3));
        assert_eq!(first_start(&haystack, "secret"), Some(CHUNK - 3));
    }

    #[test]
    fn a_match_holding_a_long_s_stops_at_or_before_its_start() {
        let haystack = format!("{} pa\u{17f}\u{17f}word", "a".repeat(5000));
        let start = first_start(&haystack, "password").expect("a candidate");
        assert!(start <= 5001, "{start}");
        let haystack = format!("{} to\u{212a}en", "a".repeat(5000));
        let start = first_start(&haystack, "token").expect("a candidate");
        assert!(start <= 5001, "{start}");
    }

    #[test]
    fn a_character_that_only_shares_a_lead_byte_does_not_stop_the_search() {
        let haystack = format!("{}Token", "a \u{2014} \u{142} ".repeat(1000));
        assert_eq!(first_start(&haystack, "token"), Some(haystack.len() - 5));
    }

    #[test]
    fn a_stop_straddling_a_window_end_is_seen() {
        let haystack = format!("{}token\u{17f}", "a".repeat(CHUNK - 1));
        assert_eq!(first_start(&haystack, "tokens"), Some(CHUNK - 1));
    }
}
