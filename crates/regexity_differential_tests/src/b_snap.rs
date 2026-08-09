use super::snap::REPL;
use regexity::Regex;
/// The byte-haystack observations, mirroring [`crate::Snap`].
///
/// Kept as a separate type rather than made generic over the haystack: the two
/// traits have distinct methods with distinct return types, and a shared
/// abstraction would have to be written by the same reasoning the emitters use,
/// which is exactly the reasoning under test.
#[derive(Debug, PartialEq, Eq)]
pub struct BSnap {
    pub is_match: bool,
    /// Every byte boundary, followed by `len + 1` and `usize::MAX`.
    pub is_match_at: Vec<bool>,
    pub find: Option<(usize, usize)>,
    pub find_at: Vec<Option<(usize, usize)>>,
    pub find_iter: Vec<(usize, usize)>,
    pub captures: Option<Vec<Option<(usize, usize)>>>,
    #[expect(
        clippy::type_complexity,
        reason = "outer optional matches contain independently optional capture-group spans"
    )]
    pub captures_at: Vec<Option<Vec<Option<(usize, usize)>>>>,
    pub captures_iter: Vec<Vec<Option<(usize, usize)>>>,
    pub captures_read: Option<Vec<Option<(usize, usize)>>>,
    #[expect(
        clippy::type_complexity,
        reason = "outer optional matches contain independently optional capture-group spans"
    )]
    pub captures_read_at: Vec<Option<Vec<Option<(usize, usize)>>>>,
    pub count: usize,
    pub count_span_bytes: usize,
    pub replace: Vec<u8>,
    pub replace_all: Vec<u8>,
    pub replacen2: Vec<u8>,
    pub split: Vec<Vec<u8>>,
    pub splitn3: Vec<Vec<u8>>,
}

/// Capture the observations from any `regexity` byte matcher.
pub fn bsnap<R: Regex<[u8]>>(re: &R, s: &[u8]) -> BSnap {
    let starts = (0..=s.len())
        .chain([s.len() + 1, usize::MAX])
        .collect::<Vec<_>>();
    let mut locs = re.capture_locations();
    let captures_read = re
        .captures_read(&mut locs, s)
        .map(|_| (0..locs.len()).map(|i| locs.get(i)).collect());

    BSnap {
        is_match: re.is_match(s),
        is_match_at: starts.iter().map(|&at| re.is_match_at(s, at)).collect(),
        find: re.find(s).map(|m| (m.start(), m.end())),
        find_at: starts
            .iter()
            .map(|&at| re.find_at(s, at).map(|m| (m.start(), m.end())))
            .collect(),
        find_iter: re.find_iter(s).map(|m| (m.start(), m.end())).collect(),
        captures: re.captures(s).map(|caps| {
            (0..caps.len())
                .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                .collect()
        }),
        captures_at: starts
            .iter()
            .map(|&at| {
                re.captures_at(s, at).map(|caps| {
                    (0..caps.len())
                        .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                        .collect()
                })
            })
            .collect(),
        captures_iter: re
            .captures_iter(s)
            .map(|caps| {
                (0..caps.len())
                    .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                    .collect()
            })
            .collect(),
        captures_read,
        captures_read_at: starts
            .iter()
            .map(|&at| {
                re.captures_read_at(&mut locs, s, at)
                    .map(|_| (0..locs.len()).map(|i| locs.get(i)).collect())
            })
            .collect(),
        count: re.count(s),
        count_span_bytes: re.count_span_bytes(s),
        replace: re.replace(s, REPL.as_bytes()).into_owned(),
        replace_all: re.replace_all(s, REPL.as_bytes()).into_owned(),
        replacen2: re.replacen(s, 2, REPL.as_bytes()).into_owned(),
        split: re.split(s).map(<[u8]>::to_vec).collect(),
        splitn3: re.splitn(s, 3).map(<[u8]>::to_vec).collect(),
    }
}

/// The byte-mode counterpart of [`crate::Evals`]. Either front-end may be `None`: byte
/// mode rejects `\p{...}` and non-ASCII class members, so a share of the parity
/// corpus simply is not byte-expressible.
pub struct BEvals {
    pub builder: Option<fn(&[u8]) -> BSnap>,
    pub mac: Option<fn(&[u8]) -> BSnap>,
}
