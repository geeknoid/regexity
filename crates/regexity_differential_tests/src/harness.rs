//! The shared comparison machinery every data-driven suite runs on.
//!
//! Owns the `regex` crate oracle and the assertion that the two `regexity`
//! front-ends agree with it and with each other.

use crate::*;
use core::iter;

/// The same observations as the Regexity matcher, from the `regex` crate oracle.
pub fn oracle_snap(re: &regex::Regex, s: &str) -> Snap {
    let starts = s
        .char_indices()
        .map(|(index, _)| index)
        .chain(iter::once(s.len()))
        .collect::<Vec<_>>();
    let mut locs = re.capture_locations();
    let captures_read = re
        .captures_read(&mut locs, s)
        .map(|_| (0..locs.len()).map(|i| locs.get(i)).collect());

    Snap {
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
        count: re.find_iter(s).count(),
        count_span_bytes: re.find_iter(s).map(|m| m.len()).sum(),
        replace: re.replace(s, REPL).into_owned(),
        replace_all: re.replace_all(s, REPL).into_owned(),
        replacen2: re.replacen(s, 2, REPL).into_owned(),
        split: re.split(s).map(str::to_owned).collect(),
        splitn3: re.splitn(s, 3).map(str::to_owned).collect(),
    }
}

/// Build the `regex`-crate oracle for `(pattern, opts)`, or `None` when the
/// option set is inexpressible (RTL / ECMAScript) or the pattern uses a
/// feature the `regex` crate lacks (it returns `Err`).
pub fn build_oracle(pattern: &str, opts: &Opts) -> Option<regex::Regex> {
    if !opts.oracle_possible() {
        return None;
    }
    let mut b = regex::RegexBuilder::new(pattern);
    b.unicode(opts.unicode)
        .case_insensitive(opts.case_insensitive)
        .multi_line(opts.multi_line)
        .dot_matches_new_line(opts.dot_matches_new_line)
        .ignore_whitespace(opts.ignore_whitespace)
        .swap_greed(opts.swap_greed)
        .crlf(opts.crlf)
        .octal(opts.octal);
    if let Some(lt) = opts.line_terminator {
        b.line_terminator(lt);
    }
    b.build().ok()
}

/// The byte-haystack observations from the `regex` crate oracle.
pub fn byte_oracle_snap(re: &regex::bytes::Regex, s: &[u8]) -> BSnap {
    let starts = (0..=s.len())
        .chain([s.len() + 1, usize::MAX])
        .collect::<Vec<_>>();
    let mut locs = re.capture_locations();
    let captures_read = re
        .captures_read(&mut locs, s)
        .map(|_| (0..locs.len()).map(|i| locs.get(i)).collect());

    BSnap {
        is_match: re.is_match(s),
        is_match_at: starts
            .iter()
            .map(|&at| at <= s.len() && re.is_match_at(s, at))
            .collect(),
        find: re.find(s).map(|m| (m.start(), m.end())),
        find_at: starts
            .iter()
            .map(|&at| {
                (at <= s.len())
                    .then(|| re.find_at(s, at))
                    .flatten()
                    .map(|m| (m.start(), m.end()))
            })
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
                (at <= s.len())
                    .then(|| re.captures_at(s, at))
                    .flatten()
                    .map(|caps| {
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
                (at <= s.len())
                    .then(|| re.captures_read_at(&mut locs, s, at))
                    .flatten()
                    .map(|_| (0..locs.len()).map(|i| locs.get(i)).collect())
            })
            .collect(),
        count: re.find_iter(s).count(),
        count_span_bytes: re.find_iter(s).map(|m| m.len()).sum(),
        replace: re.replace(s, REPL.as_bytes()).into_owned(),
        replace_all: re.replace_all(s, REPL.as_bytes()).into_owned(),
        replacen2: re.replacen(s, 2, REPL.as_bytes()).into_owned(),
        split: re.split(s).map(<[u8]>::to_vec).collect(),
        splitn3: re.splitn(s, 3).map(<[u8]>::to_vec).collect(),
    }
}

/// Build the byte-mode `regex` oracle for `pattern`, or `None` when the
/// `regex` crate cannot express it.
///
/// Unicode is forced off to match what `bytes` mode means in regexity: one
/// byte at a time, ASCII definitions for `\w`/`\d`/`\s`/`\b`, and ASCII-only
/// case folding.
pub fn build_byte_oracle(pattern: &str, opts: &Opts) -> Option<regex::bytes::Regex> {
    if !opts.oracle_possible() {
        return None;
    }
    let mut b = regex::bytes::RegexBuilder::new(pattern);
    b.unicode(false)
        .case_insensitive(opts.case_insensitive)
        .multi_line(opts.multi_line)
        .dot_matches_new_line(opts.dot_matches_new_line)
        .ignore_whitespace(opts.ignore_whitespace)
        .swap_greed(opts.swap_greed)
        .crlf(opts.crlf)
        .octal(opts.octal);
    if let Some(lt) = opts.line_terminator {
        b.line_terminator(lt);
    }
    b.build().ok()
}

/// True if `pattern` has a `$` end-anchor outside a class and unescaped (i.e.
/// one subject to the `$`/`\Z` trailing-terminator divergence).
pub fn has_end_anchor(pattern: &str) -> bool {
    let mut chars = pattern.chars().peekable();
    let mut in_class = false;
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                chars.next();
            }
            '[' if !in_class => in_class = true,
            ']' if in_class => in_class = false,
            '$' if !in_class => return true,
            _ => {}
        }
    }
    false
}

/// Compare only the *overall* match behaviour (ignoring internal capture-group
/// spans). Used for AT&T POSIX patterns, whose nested empty-loop captures
/// follow .NET semantics and legitimately differ from the `regex` crate even
/// when the overall match agrees.
pub fn overall_match_eq(a: &Snap, b: &Snap) -> bool {
    a.is_match == b.is_match && a.find == b.find && a.find_iter == b.find_iter
}
