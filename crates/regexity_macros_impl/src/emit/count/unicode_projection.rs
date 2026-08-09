use std::collections::BTreeMap;

use proc_macro2::{Ident, Literal, Span, TokenStream};
use quote::quote;

use crate::ast::{AnchorKind, BoundaryKind, Node, SingleUnit};
use crate::char_class::{Builtin, CharClass};
use crate::dialect::Dialect;
use crate::dir::Dir;
use crate::general_category::is_word_char;

use super::super::emit_context::EmitContext;
use super::super::emitter::Emitter;
use super::super::scan::{class_ascii_membership_exact, class_matches_no_non_ascii};

pub(in crate::emit) struct UnicodeCountProjection {
    units: Vec<SingleUnit>,
    terminator: u8,
    required_class_guard: TokenStream,
}

/// Marks a scalar interval with no ASCII representative.
const UNREPRESENTABLE: u8 = 0xFF;

/// Bounds the emitted interval table; finer partitions keep the scalar tests.
const MAX_INTERVALS: usize = 4096;

/// Emitted lookup from a non-ASCII scalar to its ASCII representative.
///
/// `refresh` expects `code: u32` (at least `0x80`) and the cache locals
/// `low`, `high` and `projected` in scope. It leaves the representative in
/// `projected`, and returns `None` from the enclosing function for a scalar
/// that has none. Starting with `low == high` forces the first lookup.
pub(in crate::emit) struct ScalarProjector {
    pub(in crate::emit) support: TokenStream,
    pub(in crate::emit) refresh: TokenStream,
    /// Projected ASCII representative for each 16-codepoint block in
    /// `U+0000..U+07FF` when uniform across the block, else `UNREPRESENTABLE`.
    pub(in crate::emit) two_byte_blocks: [u8; 128],
    /// Projected ASCII representative for each 1024-codepoint block in
    /// `U+0000..U+FFFF` (indexed by `((lead - 0xE0) << 2) | ((cont >> 4) & 3)`)
    /// when uniform across the block, else `UNREPRESENTABLE`.
    pub(in crate::emit) lead3_blocks: [u8; 64],
}

impl UnicodeCountProjection {
    pub(in crate::emit) fn analyze(root: &Node, opts: &EmitContext) -> Option<Self> {
        if opts.bytes
            || opts.right_to_left
            || opts.semantic_profile.dialect != Dialect::Rust
            || !opts.semantic_profile.unicode_word
            || !opts.line_terminator.is_ascii()
            || crate::reduce::min_length(root) == 0
        {
            return None;
        }
        let mut plan = Self {
            units: Vec::new(),
            terminator: opts.line_terminator,
            required_class_guard: TokenStream::new(),
        };
        plan.collect(root)?;
        let facts = super::super::plan::RequiredFacts::analyze(root, opts.bytes, opts.heuristics);
        let mut best: Option<(&CharClass, usize)> = None;
        for class in &facts.classes {
            let ranges = crate::dfa::class_ranges(class);
            let Some((ascii, high)) =
                super::super::regex::required_guards::class_lead_ranges(&ranges)
            else {
                continue;
            };
            if high.is_empty() {
                continue;
            }
            let lead_bytes: usize = ascii
                .iter()
                .chain(&high)
                .map(|&(lo, hi)| usize::from(hi) - usize::from(lo) + 1)
                .sum();
            if lead_bytes <= 64 && best.is_none_or(|(_, best_n)| lead_bytes < best_n) {
                best = Some((class, lead_bytes));
            }
        }
        if let Some((class, _)) = best {
            let rt = &opts.runtime_path;
            let em = Emitter::new(rt.clone(), Dir::Forward, 1);
            if let Some(guard) = super::super::regex::required_guards::emit_required_class_presence(
                &em,
                class,
                root,
                opts,
                &quote! { 0usize },
                &quote! { return ::core::option::Option::Some(#rt::Vec::new()); },
                false,
            ) {
                plan.required_class_guard = guard;
            }
        }
        Some(plan)
    }

    fn add(&mut self, unit: SingleUnit) -> Option<()> {
        if matches!(&unit, SingleUnit::Set(class) if !class_ascii_membership_exact(class)) {
            return None;
        }
        if !self.units.contains(&unit) {
            if self.units.len() == 125 {
                return None;
            }
            self.units.push(unit);
        }
        Some(())
    }

    fn collect(&mut self, node: &Node) -> Option<()> {
        match node {
            Node::Empty | Node::Nothing => {}
            Node::One(c) => self.add(SingleUnit::One(*c))?,
            Node::Notone(c) => self.add(SingleUnit::Notone(*c))?,
            Node::Set(class) => self.add(SingleUnit::Set(class.clone()))?,
            Node::SingleLoop { unit, .. } => self.add(unit.clone())?,
            Node::Multi(text) => {
                for c in text.chars() {
                    self.add(SingleUnit::One(c))?;
                }
            }
            Node::Concatenate(children) | Node::Alternate(children) => {
                for child in children {
                    self.collect(child)?;
                }
            }
            Node::Loop { child, .. } | Node::Capture { child, .. } | Node::Atomic(child) => {
                self.collect(child)?;
            }
            Node::Boundary(BoundaryKind::Boundary | BoundaryKind::NonBoundary)
            | Node::Anchor(
                AnchorKind::Beginning
                | AnchorKind::End
                | AnchorKind::EndZ
                | AnchorKind::Bol
                | AnchorKind::Eol
                | AnchorKind::BolCrlf
                | AnchorKind::EolCrlf,
            ) => {}
            _ => return None,
        }
        Some(())
    }

    fn signature(&self, c: char) -> u128 {
        let mut signature = u128::from(is_word_char(c))
            | (u128::from(c == '\r') << 1)
            | (u128::from(c == char::from(self.terminator)) << 2);
        for (index, unit) in self.units.iter().enumerate() {
            let member = match unit {
                SingleUnit::One(literal) => c == *literal,
                SingleUnit::Notone(literal) => c != *literal,
                SingleUnit::Set(class) => class.contains(c),
            };
            signature |= u128::from(member) << (index + 3);
        }
        signature
    }

    fn representatives(&self) -> BTreeMap<u128, u8> {
        let mut impossible = 6u128;
        for (index, unit) in self.units.iter().enumerate() {
            if matches!(unit, SingleUnit::One(c) if c.is_ascii())
                || matches!(unit, SingleUnit::Set(class) if class_matches_no_non_ascii(class))
            {
                impossible |= 1u128 << (index + 3);
            }
        }
        let mut representatives = BTreeMap::new();
        for byte in 0..128 {
            let signature = self.signature(char::from(byte));
            if signature & impossible == 0 {
                representatives.entry(signature).or_insert(byte);
            }
        }
        representatives
    }

    /// Split the non-ASCII scalars into maximal intervals that share one
    /// representative, as interval starts (closed by a `0x11_0000` sentinel)
    /// and the representative of each.
    fn intervals(&self) -> Option<(Vec<u32>, Vec<u8>)> {
        let mut cuts = vec![0x80, 0xD800, 0xE000];
        let mut cut_ranges = |ranges: &[(char, char)]| {
            for &(low, high) in ranges {
                cuts.push(u32::from(low));
                cuts.push(u32::from(high) + 1);
            }
        };
        cut_ranges(&crate::dfa::class_ranges(&CharClass::builtin(
            Builtin::Word,
        )));
        for unit in &self.units {
            match unit {
                SingleUnit::One(c) | SingleUnit::Notone(c) => cut_ranges(&[(*c, *c)]),
                SingleUnit::Set(class) => cut_ranges(&crate::dfa::class_ranges(class)),
            }
        }
        cuts.retain(|&cut| (0x80..=0x10_FFFF).contains(&cut));
        cuts.sort_unstable();
        cuts.dedup();
        let representatives = self.representatives();
        let mut starts = Vec::new();
        let mut bytes = Vec::new();
        for cut in cuts {
            // The surrogate gap holds no scalar, so it joins the interval below.
            let Some(c) = char::from_u32(cut) else {
                continue;
            };
            let byte = representatives
                .get(&self.signature(c))
                .copied()
                .unwrap_or(UNREPRESENTABLE);
            if bytes.last() != Some(&byte) {
                if bytes.len() == MAX_INTERVALS {
                    return None;
                }
                starts.push(cut);
                bytes.push(byte);
            }
        }
        starts.push(0x11_0000);
        Some((starts, bytes))
    }

    /// The bytes that non-ASCII scalars project to, or `None` when some
    /// scalar has no representative or the partition is too fine to list.
    pub(in crate::emit) fn non_ascii_representatives(&self) -> Option<Vec<u8>> {
        let (_, mut bytes) = self.intervals()?;
        bytes.sort_unstable();
        bytes.dedup();
        (!bytes.contains(&UNREPRESENTABLE)).then_some(bytes)
    }

    /// Emit a table lookup from a non-ASCII scalar to its representative, or
    /// `None` when the partition is too fine to tabulate.
    pub(in crate::emit) fn projector(
        &self,
        prefix: &str,
        rt: &TokenStream,
    ) -> Option<ScalarProjector> {
        let (starts, bytes) = self.intervals()?;
        let uniform_block = |cp_lo: u32, cp_hi: u32| -> u8 {
            if cp_lo < 0x80 || (cp_lo < 0xE000 && cp_hi > 0xD800) {
                return UNREPRESENTABLE;
            }
            let idx = starts.partition_point(|&start| start <= cp_lo);
            if idx == 0 {
                return UNREPRESENTABLE;
            }
            let idx = idx - 1;
            if starts[idx] <= cp_lo && starts[idx + 1] >= cp_hi {
                bytes[idx]
            } else {
                UNREPRESENTABLE
            }
        };
        let mut two_byte_blocks = [UNREPRESENTABLE; 128];
        for (block, slot) in two_byte_blocks.iter_mut().enumerate() {
            let cp_lo = (block as u32) * 16;
            *slot = uniform_block(cp_lo, cp_lo + 16);
        }
        let mut lead3_blocks = [UNREPRESENTABLE; 64];
        for (block, slot) in lead3_blocks.iter_mut().enumerate() {
            let cp_lo = (block as u32) * 1024;
            if cp_lo >= 0x800 {
                *slot = uniform_block(cp_lo, cp_lo + 1024);
            }
        }
        let upper = prefix.to_uppercase();
        let starts_name = Ident::new(&format!("{upper}_STARTS"), Span::call_site());
        let bytes_name = Ident::new(&format!("{upper}_BYTES"), Span::call_site());
        let starts_len = Literal::usize_unsuffixed(starts.len());
        let bytes_len = Literal::usize_unsuffixed(bytes.len());
        let starts = Literal::byte_string(
            &starts
                .iter()
                .flat_map(|start| start.to_le_bytes())
                .collect::<Vec<_>>(),
        );
        let bytes = Literal::byte_string(&bytes);
        let unrepresentable = Literal::u8_suffixed(UNREPRESENTABLE);
        Some(ScalarProjector {
            support: quote! {
                static #starts_name: [u32; #starts_len] = #rt::decode_u32s(#starts);
                static #bytes_name: [u8; #bytes_len] = *#bytes;
            },
            refresh: quote! {
                if code.wrapping_sub(low) >= high.wrapping_sub(low) {
                    let index = #starts_name.partition_point(|&start| start <= code) - 1;
                    projected = #bytes_name[index];
                    if projected == #unrepresentable {
                        return ::core::option::Option::None;
                    }
                    low = #starts_name[index];
                    high = #starts_name[index + 1];
                }
            },
            two_byte_blocks,
            lead3_blocks,
        })
    }

    pub(in crate::emit) fn emit(&self, opts: &EmitContext) -> TokenStream {
        let rt = &opts.runtime_path;
        let required_class_guard = &self.required_class_guard;
        if let Some(ScalarProjector {
            support, refresh, ..
        }) = self.projector("project_unicode", rt)
        {
            return quote! {
                #support
                #[inline(never)]
                fn project_unicode_count(bytes: &[u8]) -> ::core::option::Option<#rt::Vec<u8>> {
                    #required_class_guard
                    static NON_ASCII: #rt::ByteClass = #rt::ByteClass::new(0, u128::MAX);
                    let mut projected_bytes = #rt::Vec::with_capacity(bytes.len());
                    let (mut low, mut high, mut projected) = (0u32, 0u32, 0u8);
                    let mut from = 0usize;
                    loop {
                        let at = NON_ASCII.find(bytes, from).unwrap_or(bytes.len());
                        projected_bytes.extend_from_slice(&bytes[from..at]);
                        if at == bytes.len() { break; }
                        from = at;
                        while from < bytes.len() && bytes[from] >= 0x80 {
                            let (character, len) = #rt::decode_char(bytes, from);
                            let code = u32::from(character);
                            #refresh
                            // Count needs scalar order and class identity, not original byte offsets.
                            projected_bytes.push(projected);
                            from += len;
                        }
                    }
                    ::core::option::Option::Some(projected_bytes)
                }
            };
        }
        let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
        let tests = self.units.iter().enumerate().filter_map(|(index, unit)| {
            if matches!(unit, SingleUnit::One(c) if c.is_ascii())
                || matches!(unit, SingleUnit::Set(class) if class_matches_no_non_ascii(class))
            {
                return None;
            }
            let test = emitter.unit_test(unit, &quote!(character));
            let bit = Literal::u128_suffixed(1u128 << (index + 3));
            Some(quote! {
                if #test { signature |= #bit; }
            })
        });
        let arms = self.representatives().into_iter().map(|(signature, byte)| {
            let signature = Literal::u128_suffixed(signature);
            quote!(#signature => #byte,)
        });
        quote! {
            #[inline(never)]
            fn project_unicode_count(bytes: &[u8]) -> ::core::option::Option<#rt::Vec<u8>> {
                #required_class_guard
                static NON_ASCII: #rt::ByteClass = #rt::ByteClass::new(0, u128::MAX);
                let mut projected = #rt::Vec::with_capacity(bytes.len());
                let mut from = 0usize;
                loop {
                    let at = NON_ASCII.find(bytes, from).unwrap_or(bytes.len());
                    projected.extend_from_slice(&bytes[from..at]);
                    if at == bytes.len() { break; }
                    from = at;
                    while from < bytes.len() && bytes[from] >= 0x80 {
                        let (character, len) = #rt::decode_char(bytes, from);
                        let mut signature = u128::from(#rt::is_word_char(character));
                        #(#tests)*
                        // Count needs scalar order and class identity, not original byte offsets.
                        projected.push(match signature {
                            #(#arms)*
                            _ => return ::core::option::Option::None,
                        });
                        from += len;
                    }
                }
                ::core::option::Option::Some(projected)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn representatives_preserve_complete_scalar_membership() {
        let plan = UnicodeCountProjection {
            units: vec![
                SingleUnit::Set(CharClass::builtin(Builtin::Digit)),
                SingleUnit::Set(CharClass::builtin(Builtin::Space)),
                SingleUnit::One('1'),
                SingleUnit::One('E'),
            ],
            terminator: b'\n',
            required_class_guard: TokenStream::new(),
        };
        let representatives = plan.representatives();
        for c in [
            'é', '界', '\u{301}', '\u{200d}', '١', '\u{2003}', '\u{2028}',
        ] {
            let signature = plan.signature(c);
            let byte = representatives[&signature];
            assert_eq!(plan.signature(char::from(byte)), signature, "{c:?}");
        }
        assert_ne!(representatives[&plan.signature('١')], b'1');
        assert_ne!(representatives[&plan.signature('\u{2028}')], b'\n');
    }

    #[test]
    fn intervals_agree_with_scalar_signatures() {
        let plan = UnicodeCountProjection {
            units: vec![
                SingleUnit::Set(CharClass::builtin(Builtin::Digit)),
                SingleUnit::Set(CharClass::builtin(Builtin::Space)),
                SingleUnit::Set(CharClass::builtin(Builtin::Word)),
                SingleUnit::Notone('\n'),
                SingleUnit::One('é'),
                SingleUnit::Set(CharClass::builtin(Builtin::CharRanges(std::rc::Rc::from(
                    [('α', 'ω')],
                )))),
            ],
            terminator: b'\n',
            required_class_guard: TokenStream::new(),
        };
        let (starts, bytes) = plan.intervals().expect("partition fits the table");
        let representatives = plan.representatives();
        let projected = |code: u32| bytes[starts.partition_point(|&start| start <= code) - 1];
        let mut probes: Vec<u32> = (0x80..=0x10_FFFF).step_by(97).collect();
        for &start in &starts {
            probes.extend([start.saturating_sub(1), start, start + 1]);
        }
        for code in probes {
            let Some(c) = char::from_u32(code).filter(|c| !c.is_ascii()) else {
                continue;
            };
            let expected = representatives
                .get(&plan.signature(c))
                .copied()
                .unwrap_or(UNREPRESENTABLE);
            assert_eq!(projected(code), expected, "{c:?}");
        }
        assert_eq!(projected(u32::from('é')), UNREPRESENTABLE);
        assert_eq!(projected(u32::from('β')), UNREPRESENTABLE);
        assert!(projected(u32::from('Ж')).is_ascii_alphabetic());
    }

    #[test]
    fn unrepresentable_units_do_not_alias_ascii() {
        let plan = UnicodeCountProjection {
            units: vec![SingleUnit::One('é')],
            terminator: b'\n',
            required_class_guard: TokenStream::new(),
        };
        assert!(!plan.representatives().contains_key(&plan.signature('é')));
    }

    #[test]
    fn refuses_position_dependent_and_dialect_assertions() {
        let mut plan = UnicodeCountProjection {
            units: Vec::new(),
            terminator: b'\n',
            required_class_guard: TokenStream::new(),
        };
        for node in [
            Node::MatchStartReset,
            Node::Anchor(AnchorKind::Start),
            Node::Boundary(BoundaryKind::EcmaBoundary),
            Node::Lookaround {
                negative: false,
                behind: true,
                child: Box::new(Node::One('x')),
            },
        ] {
            assert_eq!(plan.collect(&node), None);
        }
    }
}
