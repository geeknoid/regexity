use proc_macro2::{Literal, TokenStream};
use quote::quote;

use super::super::dfa::{TableEncoding, WalkAcceleration, select_acceleration};
use super::super::heuristics::ascii_member_ranges;
use super::super::plan::byte_rank;
use crate::dfa::Dfa;
use regexity_core::dfa::{DFA_DEAD, DFA_MATCH_FLAG};

const SCALAR_PREFIX: usize = 8;

pub(in crate::emit) struct CountAcceleration {
    state: u16,
    loops: u128,
    /// The first and last idle states the walk accelerates, which differ for
    /// an idle group, and the bytes below `0x80` that keep it idle.
    idle: (u16, u16, u128),
    /// The states `idle` names, in increasing order.
    idle_states: Vec<u16>,
    /// A member of an idle group that the walk scans with its own ASCII
    /// self loops, or without a group the start state it scans beside the
    /// idle one, as [`WalkAcceleration`] chose them.
    member: Option<(u16, u128)>,
    encoding: TableEncoding,
    accelerated_from: u16,
}

/// The ASCII bytes on which a count leaves the states that hold no partial
/// match, when every match must start on one of them.
pub(in crate::emit) struct CountGate {
    exits: u128,
    idle: (u16, u16),
}

impl CountAcceleration {
    pub(in crate::emit) fn analyze(dfa: &Dfa) -> Option<Self> {
        let mut frequencies = vec![0u32; dfa.eoi_match.len()];
        let mut weights = vec![0u32; dfa.class_count];
        for byte in 0..128u8 {
            let class = usize::from(dfa.byte_classes[usize::from(byte)]);
            weights[class] += u32::from(byte_rank(byte));
        }
        for (class, &weight) in weights.iter().enumerate() {
            if weight == 0 {
                continue;
            }
            for &start in &dfa.starts {
                if let Some(state) = Self::fixed_point(dfa, start, class)
                    && !dfa.starts.contains(&state)
                {
                    frequencies[usize::from(state)] += weight;
                }
            }
        }
        let mut best = None;
        for (state, &frequency) in frequencies.iter().enumerate().skip(1) {
            if frequency == 0 {
                continue;
            }
            let Ok(state) = u16::try_from(state) else {
                break;
            };
            let row = &dfa.trans
                [usize::from(state) * dfa.class_count..(usize::from(state) + 1) * dfa.class_count];
            let mut loops = 0u128;
            let mut ranges = 0;
            let mut previous_exit = false;
            for byte in 0..128u8 {
                let exits = row[usize::from(dfa.byte_classes[usize::from(byte)])] != state;
                if exits {
                    ranges += usize::from(!previous_exit);
                } else {
                    loops |= 1u128 << byte;
                }
                previous_exit = exits;
            }
            if frequency > 0
                && ranges <= 8
                && best.as_ref().is_none_or(|(score, _)| frequency > *score)
            {
                best = Some((frequency, (state, loops)));
            }
        }
        best.map(|(_, (state, loops))| {
            let walk = WalkAcceleration::select(dfa);
            let group = walk.group.as_ref().filter(|group| group.contiguous());
            let member = if group.is_some() {
                walk.member.as_ref()
            } else {
                // A start state scanned only for its literals leaves on bytes
                // too common for a byte scan to pay.
                walk.start.as_ref().filter(|_| !walk.start_by_literals)
            }
            .map(|(state, exits, _)| {
                let loops = (0..128u8)
                    .filter(|byte| !exits.contains(byte))
                    .fold(0u128, |mask, byte| mask | (1u128 << byte));
                (*state, loops)
            });
            let (idle, idle_states) = if let Some(group) = group {
                let states = group.states();
                (
                    (states[0], states[states.len() - 1], group.ascii_loops()),
                    states.to_vec(),
                )
            } else {
                select_acceleration(dfa, &[]).map_or(
                    ((0, 0, 0), Vec::new()),
                    |(state, exits, _)| {
                        let loops = (0..128u8)
                            .filter(|byte| !exits.contains(byte))
                            .fold(0u128, |mask, byte| mask | (1u128 << byte));
                        ((state, state, loops), vec![state])
                    },
                )
            };
            let encoding = TableEncoding::of(dfa);
            // The table is encoded for the walk's states and this one, exactly
            // as `emit_table` lists them.
            let accelerated: Vec<u16> = walk.states().chain([state]).collect();
            let walked: Vec<u16> = idle_states
                .iter()
                .copied()
                .chain(member.map(|(member, _)| member))
                .chain([state])
                .collect();
            Self {
                state,
                loops,
                idle,
                idle_states,
                member,
                encoding,
                accelerated_from: encoding.accelerated_from(dfa, &accelerated, &walked),
            }
        })
    }

    /// The consuming state, as the compiler's table names it.
    pub(in crate::emit) fn state(&self) -> u16 {
        self.state
    }

    /// A gate for a count over text whose non-ASCII scalars read as the
    /// `non_ascii` bytes.
    ///
    /// It needs a set of idle states, the start states and the idle group
    /// they enter, that no non-ASCII scalar leaves and that every exit byte
    /// leaves for one state whichever member reads it. A match then starts
    /// only on an exit byte, and the walk from one does not depend on what
    /// came before it. The walk notices its return through the ids of the
    /// group, or of the one start state that follows any byte.
    pub(in crate::emit) fn gate(&self, dfa: &Dfa, non_ascii: &[u8]) -> Option<CountGate> {
        let returns: &[u16] = if dfa.starts[1..]
            .iter()
            .all(|start| self.idle_states.contains(start))
        {
            &self.idle_states
        } else if dfa.starts[1..].iter().all(|&start| start == dfa.starts[1]) {
            &dfa.starts[1..2]
        } else {
            return None;
        };
        let mut members: Vec<u16> = returns.iter().chain(&dfa.starts).copied().collect();
        members.sort_unstable();
        members.dedup();
        if members
            .iter()
            .any(|&state| dfa.eoi_match[usize::from(state)])
        {
            return None;
        }
        let step = |state: u16, byte: u8| {
            dfa.trans[usize::from(state) * dfa.class_count
                + usize::from(dfa.byte_classes[usize::from(byte)])]
        };
        let mut exits = 0u128;
        for byte in 0..128u8 {
            if members.iter().all(|&state| {
                let entry = step(state, byte);
                entry & DFA_MATCH_FLAG == 0 && members.contains(&entry)
            }) {
                continue;
            }
            let first = step(members[0], byte);
            if first & DFA_MATCH_FLAG != 0
                || members.iter().any(|&state| step(state, byte) != first)
            {
                return None;
            }
            exits |= 1u128 << byte;
        }
        if exits == 0 || non_ascii.iter().any(|&byte| exits >> byte & 1 != 0) {
            return None;
        }
        Some(CountGate {
            exits,
            idle: (
                self.encoding.id(returns[0]),
                self.encoding.id(returns[returns.len() - 1]),
            ),
        })
    }

    fn fixed_point(dfa: &Dfa, start: u16, class: usize) -> Option<u16> {
        let advance = |state| {
            let entry = dfa.trans[usize::from(state) * dfa.class_count + class];
            (entry != 0 && entry & DFA_MATCH_FLAG == 0).then_some(entry)
        };
        let mut slow = start;
        let mut fast = start;
        loop {
            slow = advance(slow)?;
            fast = advance(advance(fast)?)?;
            if slow == fast {
                return (advance(slow)? == slow).then_some(slow);
            }
        }
    }

    pub(in crate::emit) fn emit(&self, rt: &TokenStream, terminator: TokenStream) -> TokenStream {
        let state = Literal::u16_suffixed(self.encoding.id(self.state));
        let idle_first = Literal::u16_suffixed(self.encoding.id(self.idle.0));
        let idle_last = Literal::u16_suffixed(self.encoding.id(self.idle.1));
        let consuming_scan = Self::scanner(self.loops, rt);
        let idle_scan = Self::scanner(self.idle.2, rt);
        let accelerated_from = Literal::u16_suffixed(self.accelerated_from);
        let (member, member_scan) = self.member.map_or_else(
            || {
                (
                    Literal::u16_suffixed(DFA_DEAD),
                    quote!(|_: &[u8], _: usize| ::core::option::Option::None),
                )
            },
            |(state, loops)| {
                (
                    Literal::u16_suffixed(self.encoding.id(state)),
                    Self::scanner(loops, rt),
                )
            },
        );
        quote! {
            #rt::helpers::find_end_accelerated_group::<false, false, 0>(
                &tables, bytes, from, #terminator, usize::MAX, #accelerated_from,
                (#idle_first, #idle_last, #idle_scan),
                (#member, #member_scan),
                (#state, #consuming_scan),
                ::core::option::Option::None,
            )
        }
    }

    pub(in crate::emit) fn probe(&self) -> TokenStream {
        Self::loop_probe(self.loops)
    }

    pub(in crate::emit) fn idle_probe(&self) -> TokenStream {
        Self::loop_probe(self.idle.2)
    }

    /// How many trailing letters of a run decide the state a walk reaches from
    /// any of `seeds`, or `None` unless every letter path from them stays live
    /// without accepting and forgets where it began within 16 letters.
    fn letter_synchronization_depth(dfa: &Dfa, seeds: &[u16]) -> Option<usize> {
        let mut classes: Vec<_> = (b'A'..=b'Z')
            .chain(b'a'..=b'z')
            .map(|byte| usize::from(dfa.byte_classes[usize::from(byte)]))
            .collect();
        classes.sort_unstable();
        classes.dedup();
        let mut states = seeds.to_vec();
        states.sort_unstable();
        states.dedup();
        let mut at = 0;
        while at < states.len() {
            for &class in &classes {
                let entry = dfa.trans[usize::from(states[at]) * dfa.class_count + class];
                if entry == 0 || entry & DFA_MATCH_FLAG != 0 {
                    return None;
                }
                if !states.contains(&entry) {
                    if states.len() == 32 {
                        return None;
                    }
                    states.push(entry);
                }
            }
            at += 1;
        }
        if states.len() == 1 {
            return None;
        }
        let width = states.len();
        let transitions: Vec<_> = states
            .iter()
            .map(|&state| {
                classes
                    .iter()
                    .map(|&class| {
                        let next = dfa.trans[usize::from(state) * dfa.class_count + class];
                        states
                            .iter()
                            .position(|&state| state == next)
                            .expect("closed state set")
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        let mut pairs = vec![false; width * width];
        for first in 0..width {
            for second in first + 1..width {
                pairs[first * width + second] = true;
            }
        }
        for depth in 1..=16 {
            let mut next = vec![false; pairs.len()];
            for first in 0..width {
                for second in first + 1..width {
                    if !pairs[first * width + second] {
                        continue;
                    }
                    for (&a, &b) in transitions[first].iter().zip(&transitions[second]) {
                        if a != b {
                            next[a.min(b) * width + a.max(b)] = true;
                        }
                    }
                }
            }
            if !next.contains(&true) {
                return Some(depth);
            }
            if next == pairs {
                return None;
            }
            pairs = next;
        }
        None
    }

    pub(in crate::emit) fn emit_synchronized_counter(
        &self,
        dfa: &Dfa,
        rt: &TokenStream,
        tables: TokenStream,
        terminator: TokenStream,
    ) -> Option<TokenStream> {
        if self.idle_states.contains(&self.state) {
            return None;
        }
        let depth =
            Literal::usize_unsuffixed(Self::letter_synchronization_depth(dfa, &[self.state])?);
        let start_skip = Self::letter_synchronization_depth(dfa, &dfa.starts).map_or_else(
            || quote!(let walk_from = from;),
            |start_depth| {
                let start_depth = Literal::usize_unsuffixed(start_depth);
                quote! {
                    let run_end = letters.find(bytes, from).unwrap_or(bytes.len());
                    // No start state accepts or dies on a letter, and the
                    // final window restores the state the whole run reaches.
                    let walk_from = if run_end - from > #start_depth {
                        run_end - #start_depth
                    } else {
                        from
                    };
                }
            },
        );
        let state = Literal::u16_suffixed(self.encoding.id(self.state));
        let idle_first = Literal::u16_suffixed(self.encoding.id(self.idle.0));
        let idle_last = Literal::u16_suffixed(self.encoding.id(self.idle.1));
        let consuming_scan = Self::scanner(self.loops, rt);
        let idle_scan = Self::scanner(self.idle.2, rt);
        let accelerated_from = Literal::u16_suffixed(self.accelerated_from);
        let (member, member_scan) = self
            .member
            .filter(|&(member, _)| member != self.state)
            .map_or_else(
                || {
                    (
                        Literal::u16_suffixed(DFA_DEAD),
                        quote!(|_: &[u8], _: usize| ::core::option::Option::None),
                    )
                },
                |(member, loops)| {
                    (
                        Literal::u16_suffixed(self.encoding.id(member)),
                        Self::scanner(loops, rt),
                    )
                },
            );
        Some(quote! {
            #[inline(never)]
            fn count_synchronized_ascii(bytes: &[u8]) -> usize {
                static LETTER_EXITS: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                let letters = LETTER_EXITS.get_or_init(|| {
                    #rt::RangeScanner::new(&[(0, 64), (91, 96), (123, 127)], true)
                });
                let mut tables = #tables;
                tables.quit_non_ascii = false;
                let mut count = 0usize;
                let mut from = 0usize;
                while bytes.len() - from >= MIN_LEN {
                    #start_skip
                    let mut replay_until = 0usize;
                    let outcome = #rt::helpers::find_end_accelerated_group::<false, false, 0>(
                        &tables, bytes, walk_from, #terminator, usize::MAX, #accelerated_from,
                        (#idle_first, #idle_last, #idle_scan),
                        (#member, #member_scan),
                        (#state, |bytes: &[u8], at: usize| {
                            if at >= replay_until {
                                let run_end = letters.find(bytes, at).unwrap_or(bytes.len());
                                replay_until = run_end;
                                // No letter transition accepts, and the final
                                // window restores the exact state.
                                if run_end - at > #depth {
                                    return ::core::option::Option::Some(run_end - #depth);
                                }
                            }
                            let scan: fn(&[u8], usize) -> ::core::option::Option<usize> =
                                #consuming_scan;
                            scan(bytes, at)
                        }),
                        ::core::option::Option::None,
                    );
                    match outcome {
                        #rt::DfaOutcome::Found(end) => {
                            debug_assert!(end > from);
                            count += 1;
                            from = end;
                        }
                        #rt::DfaOutcome::NoMatch => break,
                        #rt::DfaOutcome::Quit => unreachable!("ASCII Count table cannot quit"),
                    }
                }
                count
            }
        })
    }

    fn loop_probe(mask: u128) -> TokenStream {
        if mask == 0 {
            return quote!(false);
        }
        let length = Literal::usize_unsuffixed(SCALAR_PREFIX * 2);
        let ranges = ascii_member_ranges(|byte| mask & (1u128 << byte) != 0);
        let ranges = ranges.iter().map(|&(lo, hi)| {
            let lo = Literal::u8_suffixed(lo);
            let hi = Literal::u8_suffixed(hi);
            quote!(#lo..=#hi)
        });
        quote! {
            bytes[..#length].iter().all(|&byte| matches!(byte, #(#ranges)|*))
        }
    }

    /// Every count walk reads ASCII bytes only, so no byte above `0x7f` is an
    /// exit.
    fn scanner(mask: u128, rt: &TokenStream) -> TokenStream {
        let exits = Literal::u128_suffixed(!mask);
        quote! {
            |bytes: &[u8], from: usize| {
                static COUNT_LOOP_EXITS: #rt::ByteClass = #rt::ByteClass::new(#exits, 0);
                COUNT_LOOP_EXITS.find(bytes, from)
            }
        }
    }
}

impl CountGate {
    /// `count_gated_unicode`, which counts a haystack with non-ASCII bytes by
    /// walking the ASCII table from each exit byte. A partial match that
    /// reaches a non-ASCII byte hands the rest, from its first byte, to
    /// `project_unicode_count` and `count_long_ascii`, or else to the
    /// `count_unicode_fallback` matcher.
    pub(in crate::emit) fn emit(&self, rt: &TokenStream, tables: &TokenStream) -> TokenStream {
        let exits = Literal::u128_suffixed(self.exits);
        let first = Literal::u16_suffixed(self.idle.0);
        let last = Literal::u16_suffixed(self.idle.1);
        quote! {
            #[inline(never)]
            fn count_gated_unicode(bytes: &[u8]) -> usize {
                static COUNT_GATE: #rt::ByteClass = #rt::ByteClass::new(#exits, 0);
                let tables = #tables;
                let mut count = 0usize;
                let mut from = 0usize;
                while let ::core::option::Option::Some(at) = COUNT_GATE.find(bytes, from) {
                    match #rt::helpers::find_end_gated(&tables, bytes, at, (#first, #last)) {
                        #rt::helpers::GatedOutcome::Found(end) => {
                            count += 1;
                            from = end;
                        }
                        #rt::helpers::GatedOutcome::Idle(next) => from = next,
                        #rt::helpers::GatedOutcome::NoMatch => break,
                        #rt::helpers::GatedOutcome::NonAscii => {
                            let rest = &bytes[at..];
                            return count + match project_unicode_count(rest) {
                                ::core::option::Option::Some(projected) => count_long_ascii(&projected),
                                ::core::option::Option::None => count_unicode_fallback::count(rest),
                            };
                        }
                    }
                }
                count
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_alternatives_do_not_hide_deeper_consuming_loops() {
        let member = crate::RegexBuilder::new("Deep", r"\b[0-9]{6,12}\b|\b[0-9]+:[0-9]+\b")
            .dialect(crate::dialect::Dialect::Rust)
            .analyze()
            .expect("fixture compiles");
        let dfa = &member.ctx.programs.ascii_dfa().expect("ASCII DFA").forward;
        let plan = CountAcceleration::analyze(dfa).expect("consuming digit loop");
        let class = usize::from(dfa.byte_classes[usize::from(b'2')]);
        let mut state = dfa.starts[0];
        for _ in 0..32 {
            state = dfa.trans[usize::from(state) * dfa.class_count + class];
            assert_eq!(state & DFA_MATCH_FLAG, 0);
        }
        assert_eq!(plan.state, state);
        assert_eq!(
            dfa.trans[usize::from(state) * dfa.class_count + class],
            state
        );
        for byte in b'0'..=b'9' {
            assert_ne!(plan.loops & (1u128 << byte), 0);
        }
    }

    #[test]
    fn repeated_byte_cycles_do_not_become_accelerated_self_loops() {
        let mut transitions = vec![0; 4 * 256];
        transitions[256 + usize::from(b'2')] = 2;
        transitions[2 * 256 + usize::from(b'2')] = 1;
        transitions[256 + usize::from(b' ')] = 3;
        transitions[3 * 256 + usize::from(b' ')] = 3;
        let dfa = Dfa {
            byte_classes: std::array::from_fn(|byte| byte as u8),
            class_count: 256,
            trans: transitions,
            eoi_match: vec![false; 4],
            starts: [1; 4],
            literal_start: false,
        };
        assert_eq!(
            CountAcceleration::fixed_point(&dfa, 1, usize::from(b'2')),
            None
        );
        let plan = CountAcceleration::analyze(&dfa).expect("space self-loop");
        assert_eq!(plan.state, 3);
        assert_eq!(plan.loops, 1u128 << b' ');
    }

    #[test]
    fn count_prefers_the_consuming_letter_loop_and_preserves_every_exit() {
        let member = crate::RegexBuilder::new(
            "Error",
            r#"(?i)(\b(ERROR|ERR|FATAL|PANIC|EXCEPTION|TRACEBACK|FAIL|FAILED|FAILURE|WARN|WARNING)\b|[A-Za-z]+Error\b|[A-Za-z]+Exception\b|^\s+at\s|^\s+File "|\.go:\d+|:\d+:\d+:|^\s*--->|caused by|\bexit status [1-9])"#,
        )
        .dialect(crate::dialect::Dialect::Rust)
        .analyze()
        .expect("fixture compiles");
        let dfa = &member.ctx.dfa.as_ref().expect("DFA").forward;
        let plan = CountAcceleration::analyze(dfa).expect("consuming self-loop");
        let mut state = dfa.starts[0];
        for _ in 0..16 {
            state = dfa.trans[usize::from(state) * dfa.class_count
                + usize::from(dfa.byte_classes[usize::from(b'a')])];
        }
        assert_eq!(plan.state, state);
        let depth = CountAcceleration::letter_synchronization_depth(dfa, &[plan.state])
            .expect("letter suffix state has bounded synchronization");
        assert!((1..=16).contains(&depth));
        for byte in 0..128u8 {
            let entry = dfa.trans[usize::from(plan.state) * dfa.class_count
                + usize::from(dfa.byte_classes[usize::from(byte)])];
            assert_eq!(plan.loops & (1u128 << byte) != 0, entry == plan.state);
        }
    }

    #[test]
    fn synchronized_letter_windows_restore_every_reachable_state() {
        let mut trans = vec![0; 4 * 256];
        for state in 1..=3 {
            for byte in (b'A'..=b'Z').chain(b'a'..=b'z') {
                trans[state * 256 + usize::from(byte)] = match (state, byte) {
                    (_, b'A') => 2,
                    (2, b'B') => 3,
                    _ => 1,
                };
            }
        }
        let dfa = Dfa {
            byte_classes: std::array::from_fn(|byte| byte as u8),
            class_count: 256,
            trans,
            eoi_match: vec![false, false, false, true],
            starts: [1; 4],
            literal_start: false,
        };
        let depth = CountAcceleration::letter_synchronization_depth(&dfa, &[1])
            .expect("finite suffix window");
        for mut index in 0..3usize.pow(6) {
            let mut bytes = Vec::new();
            for _ in 0..6 {
                bytes.push(b'A' + (index % 3) as u8);
                index /= 3;
            }
            let walk = |mut state: u16, bytes: &[u8]| {
                for &byte in bytes {
                    state = dfa.trans[usize::from(state) * 256 + usize::from(byte)];
                }
                state
            };
            let replayed = walk(1, &bytes[bytes.len() - depth..]);
            for start in 1..=3 {
                assert_eq!(walk(start, &bytes), replayed, "{bytes:?}, state {start}");
            }
        }
    }

    #[test]
    fn accepting_letter_paths_and_persistent_cycles_refuse_synchronization() {
        let mut trans = vec![0; 3 * 256];
        for state in 1..=2 {
            for byte in (b'A'..=b'Z').chain(b'a'..=b'z') {
                trans[state * 256 + usize::from(byte)] = 3 - state as u16;
            }
        }
        let mut dfa = Dfa {
            byte_classes: std::array::from_fn(|byte| byte as u8),
            class_count: 256,
            trans,
            eoi_match: vec![false; 3],
            starts: [1; 4],
            literal_start: false,
        };
        assert_eq!(
            CountAcceleration::letter_synchronization_depth(&dfa, &[1]),
            None
        );
        dfa.trans[256 + usize::from(b'A')] |= DFA_MATCH_FLAG;
        assert_eq!(
            CountAcceleration::letter_synchronization_depth(&dfa, &[1]),
            None
        );
    }

    #[test]
    fn accepting_transitions_are_exits_even_when_the_destination_loops() {
        let mut transitions = vec![0; 3 * 256];
        transitions[256 + usize::from(b' ')] = 2;
        transitions[2 * 256 + usize::from(b' ')] = 2;
        transitions[2 * 256 + usize::from(b'a')] = 2 | DFA_MATCH_FLAG;
        let dfa = Dfa {
            byte_classes: std::array::from_fn(|byte| byte as u8),
            class_count: 256,
            trans: transitions,
            eoi_match: vec![false; 3],
            starts: [1; 4],
            literal_start: false,
        };
        let plan = CountAcceleration::analyze(&dfa).expect("space self-loop");
        assert_eq!(plan.state, 2);
        assert!(plan.loops & (1u128 << b' ') != 0);
        assert!(plan.loops & (1u128 << b'a') == 0);
    }
}
