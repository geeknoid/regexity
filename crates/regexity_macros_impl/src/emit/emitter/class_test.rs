//! Turning a character class into the boolean expression that tests it.
//!
//! Emitted inline rather than called, so the optimizer sees the constants.

use proc_macro2::{Ident, Literal, Span, TokenStream};
use quote::quote;

use crate::ast::SingleUnit;
use crate::char_class::{Builtin, CharClass, ClassItem, SetOp, boolean_property_method};
use crate::emit::*;

pub(in crate::emit) fn is_unicode_letter_class(cc: &CharClass) -> bool {
    !cc.negated
        && cc.ops.is_empty()
        && matches!(
            cc.items.as_slice(),
            [ClassItem::Builtin(Builtin::UnicodeCategory(name))]
                if crate::unicode::categories::category_mask(name) == Some(0x1F)
        )
}

impl Emitter {
    pub(in crate::emit) fn unit_test(&self, unit: &SingleUnit, cexpr: &TokenStream) -> TokenStream {
        match unit {
            SingleUnit::One(c) => {
                let lit = Literal::character(*c);
                quote! { #cexpr == #lit }
            }
            SingleUnit::Notone(c) => {
                let lit = Literal::character(*c);
                quote! { #cexpr != #lit }
            }
            SingleUnit::Set(cc) => self.class_test(cc, cexpr),
        }
    }

    pub(in crate::emit) fn class_test(&self, cc: &CharClass, cexpr: &TokenStream) -> TokenStream {
        if let Some(lower) = set_as_case_pair(cc) {
            let lower = Literal::u32_suffixed(lower as u32);
            // Keep the full scalar value so non-ASCII inputs cannot alias the pair.
            return quote! { ((#cexpr as u32) | 0x20) == #lower };
        }
        // A contiguous ASCII bitmap is cheaper as a range than a 128-bit shift.
        if let Some(mask) = ascii_bitmap(cc) {
            let lo = mask.trailing_zeros();
            let hi = mask.ilog2();
            let base = if mask.count_ones() == hi - lo + 1 {
                quote! { ::core::matches!(#cexpr as u32, #lo..=#hi) }
            } else {
                let m = Literal::u128_suffixed(mask);
                quote! {
                    ((#cexpr as u32) < 128 && ((#m >> (#cexpr as u32)) & 1) != 0)
                }
            };
            return if cc.negated {
                quote! { !(#base) }
            } else {
                base
            };
        }
        // Set operations fold left-to-right, which is exactly how the operands
        // were accumulated, so a plain sequential wrap reproduces the grammar's
        // associativity. Negation is outermost.
        let mut acc = self.items_test(&cc.items, cexpr);
        for (op, rhs) in &cc.ops {
            let r = self.class_test(rhs, cexpr);
            acc = match op {
                SetOp::Union => quote! { ((#acc) || (#r)) },
                SetOp::Intersection => quote! { ((#acc) && (#r)) },
                SetOp::Difference => quote! { ((#acc) && !(#r)) },
                SetOp::SymmetricDifference => quote! { ((#acc) != (#r)) },
            };
        }
        if cc.negated {
            quote! { !(#acc) }
        } else {
            acc
        }
    }

    pub(in crate::emit) fn items_test(
        &self,
        items: &[ClassItem],
        cexpr: &TokenStream,
    ) -> TokenStream {
        if items.is_empty() {
            return quote! { false };
        }

        // Collect the plain ranges into one `matches!` rather than emitting a
        // `(lo..=hi).contains(&c)` term per range in a `||` chain.
        //
        // `Builtin::CharRanges` a few lines below has always done this, and the
        // note there is the reason: the compiler lowers a `matches!` over char
        // ranges to a jump table or a binary search, where it lowers a chain of
        // `contains` calls to a sequential scan. Hand-written multi-range classes
        // never reached that lowering. All-ASCII range-only classes do not come
        // through here at all -- `ascii_bitmap` turns those into a 128-bit
        // membership mask -- so this is the non-ASCII path.
        //
        // Reordering the ranges ahead of any builtin terms is sound because every
        // term is a pure predicate on the same expression and they are combined
        // with `||`.
        let ranges: Vec<(char, char)> = items
            .iter()
            .filter_map(|item| match item {
                ClassItem::Range(lo, hi) => Some((*lo, *hi)),
                ClassItem::Builtin(_) => None,
            })
            .collect();

        // One range is already a single comparison; grouping it would only add a
        // `matches!` around it and move the codegen-size baseline for no gain.
        if ranges.len() < 4 {
            let tests = items.iter().map(|item| self.item_test(item, cexpr));
            return quote! { #( (#tests) )||* };
        }

        let arms = range_match_arms(&ranges);
        let ranges_test = quote! { ::core::matches!(#cexpr, #( #arms )|* ) };
        let builtins = items
            .iter()
            .filter(|item| matches!(item, ClassItem::Builtin(_)))
            .map(|item| self.item_test(item, cexpr));
        quote! { (#ranges_test) #( || (#builtins) )* }
    }

    pub(in crate::emit) fn item_test(&self, item: &ClassItem, cexpr: &TokenStream) -> TokenStream {
        match item {
            ClassItem::Range(lo, hi) if lo == hi => {
                let lit = Literal::character(*lo);
                quote! { #cexpr == #lit }
            }
            ClassItem::Range(lo, hi) => {
                let lo = Literal::character(*lo);
                let hi = Literal::character(*hi);
                quote! { (#lo..=#hi).contains(&(#cexpr)) }
            }
            ClassItem::Builtin(b) => self.builtin_test(b, cexpr),
        }
    }

    pub(in crate::emit) fn builtin_test(&self, b: &Builtin, cexpr: &TokenStream) -> TokenStream {
        let rt = &self.rt;
        match b {
            Builtin::Digit => quote! { #rt::is_digit(#cexpr) },
            Builtin::NotDigit => quote! { !#rt::is_digit(#cexpr) },
            Builtin::Word => quote! { #rt::is_word_char(#cexpr) },
            Builtin::NotWord => quote! { !#rt::is_word_char(#cexpr) },
            Builtin::Space => quote! { #rt::is_space(#cexpr) },
            Builtin::NotSpace => quote! { !#rt::is_space(#cexpr) },
            Builtin::PythonWord => quote! { #rt::is_word_char_python(#cexpr) },
            Builtin::PythonNotWord => quote! { !#rt::is_word_char_python(#cexpr) },
            Builtin::PythonSpace => quote! { #rt::is_space_python(#cexpr) },
            Builtin::PythonNotSpace => quote! { !#rt::is_space_python(#cexpr) },
            Builtin::DotNetWord => quote! { #rt::is_word_char_dotnet(#cexpr) },
            Builtin::DotNetNotWord => quote! { !#rt::is_word_char_dotnet(#cexpr) },
            Builtin::AsciiDigit => quote! { ::core::matches!(#cexpr, '0'..='9') },
            Builtin::AsciiNotDigit => quote! { !::core::matches!(#cexpr, '0'..='9') },
            Builtin::AsciiWord => {
                quote! { ::core::matches!(#cexpr, '0'..='9' | 'A'..='Z' | 'a'..='z' | '_') }
            }
            Builtin::AsciiNotWord => {
                quote! { !::core::matches!(#cexpr, '0'..='9' | 'A'..='Z' | 'a'..='z' | '_') }
            }
            Builtin::AsciiSpace => {
                quote! { ::core::matches!(#cexpr, ' ' | '\t' | '\n' | '\r' | '\u{0B}' | '\u{0C}') }
            }
            Builtin::AsciiNotSpace => {
                quote! { !::core::matches!(#cexpr, ' ' | '\t' | '\n' | '\r' | '\u{0B}' | '\u{0C}') }
            }
            // A general category resolves to a bitmask at build time and a boolean
            // property to a direct `char` predicate call, so in neither case does
            // the property name survive into the generated code. Passing it as a
            // `&str` means re-matching it against a table once per character
            // tested, which is what `in_category_mask` was introduced to stop; the
            // boolean properties are reached only when the `unicode-bool` feature
            // is off, which is why they kept the string form for so long.
            Builtin::UnicodeCategory(name) => unicode_category_test(rt, name, cexpr),
            Builtin::NotUnicodeCategory(name) => {
                let test = unicode_category_test(rt, name, cexpr);
                quote! { !(#test) }
            }
            Builtin::CategoryMask(mask) => quote! { #rt::in_category_mask(#mask, #cexpr) },
            Builtin::NotCategoryMask(mask) => {
                quote! { !#rt::in_category_mask(#mask, #cexpr) }
            }
            Builtin::CharRanges(ranges) => {
                if ranges.is_empty() {
                    return quote! { false };
                }
                let arms = range_match_arms(ranges);
                quote! { ::core::matches!(#cexpr, #( #arms )|* ) }
            }
            Builtin::NotCharRanges(ranges) => {
                if ranges.is_empty() {
                    return quote! { true };
                }
                let arms = range_match_arms(ranges);
                quote! { !::core::matches!(#cexpr, #( #arms )|* ) }
            }
            Builtin::CaseFolded {
                inner,
                ascii,
                negated,
            } => {
                let var = quote! { __regexity_cf };
                let inner_test = self.builtin_test(inner, &var);
                let helper = case_folding_helper(rt, *ascii);
                let test = quote! { #helper(#cexpr, |#var: char| #inner_test) };
                if *negated {
                    quote! { !#test }
                } else {
                    test
                }
            }
        }
    }
}

/// The test for `\p{name}`, with the property name resolved at build time.
///
/// A general category becomes a bitmask test; a boolean property becomes a direct
/// call to the `char` predicate that answers it. Only a name that is neither is
/// handed to the runtime as a string, and no name currently reaches that arm --
/// it stays so that an unrecognized property degrades to a slow answer rather
/// than a wrong one.
fn unicode_category_test(rt: &TokenStream, name: &str, cexpr: &TokenStream) -> TokenStream {
    if let Some(mask) = crate::unicode::categories::category_mask(name) {
        quote! { #rt::in_category_mask(#mask, #cexpr) }
    } else if let Some(method) = boolean_property_method(name) {
        let method = Ident::new(method, Span::call_site());
        quote! { (#cexpr).#method() }
    } else {
        quote! { #rt::in_unicode_category(#name, #cexpr) }
    }
}
