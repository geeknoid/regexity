use crate::snap::REPL;
/// The byte-haystack counterpart of [`crate::Snap`].
#[derive(Debug, PartialEq, Eq)]
pub struct BSnap {
    pub is_match: bool,
    /// Offsets are every byte boundary, then `len + 1` and `usize::MAX`.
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

/// Snapshot a compiled `regexity` byte matcher.
pub fn bsnap<R: regexity::Regex<[u8]>>(re: &R, s: &[u8]) -> BSnap {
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
        captures: re.captures(s).map(|c| {
            (0..c.len())
                .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                .collect()
        }),
        captures_at: starts
            .iter()
            .map(|&at| {
                re.captures_at(s, at).map(|c| {
                    (0..c.len())
                        .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                        .collect()
                })
            })
            .collect(),
        captures_iter: re
            .captures_iter(s)
            .map(|c| {
                (0..c.len())
                    .map(|i| c.get(i).map(|m| (m.start(), m.end())))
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

/// Snapshot an independently compiled Unicode-off byte oracle.
///
/// Out-of-range origins use regexity's documented no-match contract, rather
/// than invoking the reference engine outside its supported search range.
pub fn bsnap_of_regex_oracle(oracle: &regex::bytes::Regex, haystack: &[u8]) -> BSnap {
    let starts = (0..=haystack.len())
        .chain([haystack.len() + 1, usize::MAX])
        .collect::<Vec<_>>();
    let mut locs = oracle.capture_locations();
    let captures_read = oracle
        .captures_read(&mut locs, haystack)
        .map(|_| (0..locs.len()).map(|i| locs.get(i)).collect());

    BSnap {
        is_match: oracle.is_match(haystack),
        is_match_at: starts
            .iter()
            .map(|&at| at <= haystack.len() && oracle.is_match_at(haystack, at))
            .collect(),
        find: oracle.find(haystack).map(|m| (m.start(), m.end())),
        find_at: starts
            .iter()
            .map(|&at| {
                (at <= haystack.len())
                    .then(|| oracle.find_at(haystack, at))
                    .flatten()
                    .map(|m| (m.start(), m.end()))
            })
            .collect(),
        find_iter: oracle
            .find_iter(haystack)
            .map(|m| (m.start(), m.end()))
            .collect(),
        captures: oracle.captures(haystack).map(|c| {
            (0..c.len())
                .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                .collect()
        }),
        captures_at: starts
            .iter()
            .map(|&at| {
                (at <= haystack.len())
                    .then(|| oracle.captures_at(haystack, at))
                    .flatten()
                    .map(|c| {
                        (0..c.len())
                            .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                            .collect()
                    })
            })
            .collect(),
        captures_iter: oracle
            .captures_iter(haystack)
            .map(|c| {
                (0..c.len())
                    .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                    .collect()
            })
            .collect(),
        captures_read,
        captures_read_at: starts
            .iter()
            .map(|&at| {
                (at <= haystack.len())
                    .then(|| oracle.captures_read_at(&mut locs, haystack, at))
                    .flatten()
                    .map(|_| (0..locs.len()).map(|i| locs.get(i)).collect())
            })
            .collect(),
        count: oracle.find_iter(haystack).count(),
        count_span_bytes: oracle.find_iter(haystack).map(|m| m.len()).sum(),
        replace: oracle.replace(haystack, REPL.as_bytes()).into_owned(),
        replace_all: oracle.replace_all(haystack, REPL.as_bytes()).into_owned(),
        replacen2: oracle.replacen(haystack, 2, REPL.as_bytes()).into_owned(),
        split: oracle.split(haystack).map(<[u8]>::to_vec).collect(),
        splitn3: oracle.splitn(haystack, 3).map(<[u8]>::to_vec).collect(),
    }
}
