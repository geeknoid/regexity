use core::iter;

use crate::snap::REPL;
/// Complete observable output for all three streaming operations under every
/// one-cut partition of a haystack.
#[derive(Debug, PartialEq, Eq)]
pub struct PushSnap {
    pub find: Vec<Vec<(u64, u64)>>,
    pub replacement: Vec<String>,
    pub split: Vec<Vec<String>>,
}

/// Snapshot every push operation at every valid one-cut partition.
pub fn push_snap<R>(s: &str) -> PushSnap
where
    R: regexity::Regex + regexity::Pushable,
    <R as regexity::Pushable>::Pusher: regexity::Push<str>,
{
    use regexity::{Fields, Push};

    let cuts = s
        .char_indices()
        .map(|(index, _)| index)
        .chain(iter::once(s.len()));
    let mut find = Vec::new();
    let mut replacement = Vec::new();
    let mut split = Vec::new();
    for cut in cuts {
        let mut pusher = R::pusher();
        let mut matches = Vec::new();
        pusher.push(&s[..cut], |m| matches.push((m.start(), m.end())));
        pusher.push(&s[cut..], |m| matches.push((m.start(), m.end())));
        pusher.finish(|m| matches.push((m.start(), m.end())));
        find.push(matches);

        let mut pusher = R::pusher();
        let mut output = String::new();
        let mut replacement_template = REPL;
        pusher.push_replace(&s[..cut], &mut replacement_template, &mut output);
        pusher.push_replace(&s[cut..], &mut replacement_template, &mut output);
        pusher.finish_replace(&mut replacement_template, &mut output);
        replacement.push(output);

        let mut pusher = R::pusher();
        let mut fields = Fields::<str>::new();
        pusher.push_split(&s[..cut], &mut fields);
        pusher.push_split(&s[cut..], &mut fields);
        pusher.finish_split(&mut fields);
        split.push(fields.into_vec());
    }
    PushSnap {
        find,
        replacement,
        split,
    }
}
