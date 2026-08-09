//! Small free helpers shared by the parsing stages.

use crate::ast::{INFINITE, LoopKind, Node, SingleUnit};

/// Build a loop node, specializing to `SingleLoop` when the body is a single-char unit.
pub(super) fn make_loop(atom: Node, min: u32, max: u32, kind: LoopKind) -> Node {
    if let Some(unit) = single_unit(&atom) {
        return Node::SingleLoop {
            unit,
            min,
            max,
            kind,
        };
    }
    Node::Loop {
        child: Box::new(atom),
        min,
        max,
        kind,
    }
}

pub(super) fn single_unit(node: &Node) -> Option<SingleUnit> {
    match node {
        Node::One(c) => Some(SingleUnit::One(*c)),
        Node::Notone(c) => Some(SingleUnit::Notone(*c)),
        Node::Set(cc) => Some(SingleUnit::Set(cc.clone())),
        _ => None,
    }
}

/// Scan a `(?<name>` / `(?'name'` / `(?P<name>` capture-group name starting at the
/// `(` index. Returns `None` for non-capturing constructs (lookaround, `(?P=name)`).
pub(super) fn scan_group_name(chars: &[char], open_paren: usize) -> Option<String> {
    // chars[open_paren] == '(' , chars[open_paren+1] == '?'
    let mut i = open_paren + 2;
    // Python-style `(?P<name>`: skip the 'P' so the `<` branch below handles it.
    if chars.get(i) == Some(&'P') && chars.get(i + 1) == Some(&'<') {
        i += 1;
    }
    let close = match chars.get(i) {
        Some('<') => {
            // Lookbehind forms are assertions, not captures.
            match chars.get(i + 1) {
                Some('=' | '!') => return None,
                _ => '>',
            }
        }
        Some('\'') => '\'',
        _ => return None,
    };
    i += 1;
    let (name, end) = scan_until(chars, i, close);
    (chars.get(end) == Some(&close)).then_some(name)
}

/// Collect characters from `chars[start..]` up to (but not including) the first
/// `close`, returning the collected string and the stop index (the position of
/// `close`, or `chars.len()` if it was never found).
///
/// The index walk is isolated here and skipped for mutation testing: mutating the
/// cursor `+= 1` to `*=`/`-=` produces a non-terminating scan that hangs macro
/// expansion (this runs at build time), so those mutants can only ever time out.
#[cfg_attr(test, mutants::skip)]
pub(super) fn scan_until(chars: &[char], start: usize, close: char) -> (String, usize) {
    let mut name = String::new();
    let mut i = start;
    while let Some(&c) = chars.get(i) {
        if c == close {
            break;
        }
        name.push(c);
        i += 1;
    }
    (name, i)
}

/// Render a `(min, max)` width range the way an error message wants it.
pub(super) fn describe_width(min: u32, max: u32) -> String {
    match (min, max) {
        (_, INFINITE) => format!("{min} or more characters"),
        (a, b) if a == b => format!("exactly {a} character{}", if a == 1 { "" } else { "s" }),
        (a, b) => format!("between {a} and {b} characters"),
    }
}
