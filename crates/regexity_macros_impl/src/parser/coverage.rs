//! Probes that exercise helpers reachable only behind dialect gates.

use crate::ast::{Node, set_node};
use crate::builder::regex_options::RegexOptions;
use crate::char_class::CharClass;
use crate::dialect::Dialect;
use crate::fast_hash::FastHashMap;

use super::*;

#[cfg(test)]
pub(crate) fn coverage_probe_helpers() {
    let mut p = Parser {
        chars: "1,2x".chars().collect(),
        pos: 0,
        next_capture: 0,
        open_captures: Vec::new(),
        capture_names: FastHashMap::default(),
        declared_names: FastHashMap::default(),
        options: RegexOptions::NONE,
        // Coverage probes drive the parser directly and predate dialects, so
        // they use the most permissive one.
        profile: Dialect::Pcre.profile(),
        capture_count_final: 0,
        line_terminator: b'\n',
        depth: 0,
        assertion_depth: 0,
        behind_depth: 0,
        duplicate_name: None,
    };
    let _ = p.parse_brace_quantifier();

    let mut p = Parser {
        chars: "42949672960".chars().collect(),
        ..p
    };
    p.pos = 0;
    let _ = p.parse_int();
    let mut p = Parser {
        chars: "x".chars().collect(),
        ..p
    };
    p.pos = 0;
    let _ = p.looks_like_quantifier();
    p.chars = "{1x".chars().collect();
    p.pos = 0;
    let _ = p.looks_like_quantifier();
    p.chars = "x".chars().collect();
    p.pos = 0;
    let _ = p.parse_int();
    let mut p = Parser {
        chars: Vec::new(),
        ..p
    };
    p.pos = 0;
    let _ = p.parse_atom();

    let mut p = Parser {
        chars: "1".chars().collect(),
        pos: 0,
        next_capture: 0,
        open_captures: Vec::new(),
        capture_names: FastHashMap::default(),
        declared_names: FastHashMap::default(),
        options: RegexOptions::IGNORE_CASE,
        profile: Dialect::Pcre.profile(),
        capture_count_final: 0,
        line_terminator: b'\n',
        depth: 0,
        assertion_depth: 0,
        behind_depth: 0,
        duplicate_name: None,
    };
    let _ = p.literal_node('1');
    let _ = p.read_group_name('>');

    let mut p = Parser {
        chars: "12a".chars().collect(),
        pos: 0,
        next_capture: 0,
        open_captures: Vec::new(),
        capture_names: FastHashMap::default(),
        declared_names: FastHashMap::default(),
        options: RegexOptions::NONE,
        // Coverage probes drive the parser directly and predate dialects, so
        // they use the most permissive one.
        profile: Dialect::Pcre.profile(),
        capture_count_final: 0,
        line_terminator: b'\n',
        depth: 0,
        assertion_depth: 0,
        behind_depth: 0,
        duplicate_name: None,
    };
    let _ = p.try_read_cond_reference();
    p.chars = "name)".chars().collect();
    p.pos = 0;
    p.capture_names.insert("name".into(), 1);
    let _ = p.try_read_cond_reference();

    let mut p = Parser {
        chars: "S".chars().collect(),
        pos: 0,
        next_capture: 0,
        open_captures: Vec::new(),
        capture_names: FastHashMap::default(),
        declared_names: FastHashMap::default(),
        options: RegexOptions::NON_UNICODE,
        profile: Dialect::Pcre.profile(),
        capture_count_final: 0,
        line_terminator: b'\n',
        depth: 0,
        assertion_depth: 0,
        behind_depth: 0,
        duplicate_name: None,
    };
    let _ = p.try_parse_class_shorthand();
    p.chars = "s".chars().collect();
    p.pos = 0;
    let _ = p.try_parse_class_shorthand();
    p.chars = "p".chars().collect();
    p.pos = 0;
    let _ = p.try_parse_class_shorthand();

    let mut p = Parser {
        chars: "[a]".chars().collect(),
        pos: 0,
        next_capture: 0,
        open_captures: Vec::new(),
        capture_names: FastHashMap::default(),
        declared_names: FastHashMap::default(),
        options: RegexOptions::IGNORE_CASE,
        profile: Dialect::Pcre.profile(),
        capture_count_final: 0,
        line_terminator: b'\n',
        depth: 0,
        assertion_depth: 0,
        behind_depth: 0,
        duplicate_name: None,
    };
    let _ = p.parse_char_class();
    p.chars = "[a-z-[b]c]".chars().collect();
    p.pos = 0;
    let _ = p.parse_char_class();
    let _ = set_node(CharClass::single('x'));
    let _ = single_unit(&Node::Notone('x'));
    let _ = scan_group_name(&"(?<abc".chars().collect::<Vec<_>>(), 0);
    let _ = parse_with(
        "(?U)a++",
        RegexOptions::NONE,
        b'\n',
        Dialect::Pcre.profile(),
    );
    let _ = parse_with(
        "(a)?(?(1)b)",
        RegexOptions::NONE,
        b'\n',
        Dialect::Pcre.profile(),
    );
}
