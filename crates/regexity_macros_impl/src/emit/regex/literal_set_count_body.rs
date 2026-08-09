use super::{
    CharClass, CountLowering, Dir, EmitContext, Emitter, Literal, OptionalPrefixLiteralsCount,
    TokenStream, disjoint_class_literal_starts, emit_disjoint_class_literal_count,
    emit_independent_literal_count, emit_leading_literal_count, emit_optional_affix_count_dispatch,
    emit_paired_class_count, emit_terminal_literal_count, lower_single_class_with,
    optional_affix_count_literals, quote,
};

/// The pure-literal-set route's count families, as owned lowering descriptors
/// (P7): analysis over the literals, never tokens, until one of them wins.
pub(super) enum LiteralSetCountBody {
    CommonPrefixClassSuffix(Vec<u8>, Vec<(u8, Vec<u8>)>),
    DisjointSuffixLiterals(Vec<u8>, Vec<u8>),
    OptionalPrefixLiterals(Box<OptionalPrefixLiteralsCount>),
    /// The floor: the literal set counts itself, through whichever
    /// specialization the set's own shape already admits.
    Ordinary,
}

/// What the literal-set route's selected count family lowers from.
pub(super) struct LiteralSetCountContext<'a> {
    pub(super) rt: &'a TokenStream,
    pub(super) opts: &'a EmitContext,
    pub(super) paired_class: Option<(CharClass, [u8; 2])>,
    pub(super) disjoint_class: Option<(CharClass, Vec<String>)>,
    pub(super) disjoint_class_short_only: bool,
    pub(super) leading_literals: Option<(Vec<u8>, Vec<u8>)>,
    pub(super) independent_literals: Option<Vec<String>>,
    pub(super) terminal_literal: Option<u8>,
    /// The literals the emitted set is built from -- the compact folds where
    /// those are in use, and the pattern's own alternatives otherwise.
    pub(super) literals: &'a [String],
    /// Whether every literal is a two-byte ASCII pair, which the set counts
    /// with a SIMD pair scan instead of a full automaton.
    pub(super) ascii_pair: bool,
    /// The literals a merged two-byte-Unicode set counts, when one applies.
    pub(super) merged_unicode: Option<&'a [String]>,
    /// The shared ASCII punctuation byte every folded literal carries, and
    /// its offset, when one exists.
    pub(super) folded_probe: Option<(u8, usize)>,
}

impl<'a> CountLowering<LiteralSetCountContext<'a>> for LiteralSetCountBody {
    const EXPRESSION: bool = true;

    fn lower(self, context: &mut LiteralSetCountContext<'a>) -> TokenStream {
        let rt = context.rt;
        match self {
            Self::CommonPrefixClassSuffix(prefix, branches) => {
                let prefix = Literal::byte_string(&prefix);
                let branches = branches.iter().map(|(separator, suffix)| {
                    let separator = Literal::u8_unsuffixed(*separator);
                    let suffix = Literal::byte_string(suffix);
                    quote! {
                        #rt::CommonPrefixClassSuffix {
                            separator: #separator,
                            suffix: #suffix,
                        }
                    }
                });
                quote! {
                    #rt::count_common_prefix_class_suffixes(
                        bytes,
                        #prefix,
                        PREFIX_FINDER.get_or_init(|| #rt::Substring::new_count_prefix(#prefix)),
                        &[#(#branches),*],
                    )
                }
            }
            Self::DisjointSuffixLiterals(first, second) => {
                let first_len = first.len();
                let second_len = second.len();
                let first = Literal::byte_string(&first);
                let second = Literal::byte_string(&second);
                quote! {
                    {
                        const LITERALS: #rt::DisjointSuffixLiterals<'static, #first_len, #second_len> =
                            #rt::DisjointSuffixLiterals::new(#first, #second);
                        LITERALS.count(bytes)
                    }
                }
            }
            Self::OptionalPrefixLiterals(plan) => {
                let suffix = Literal::byte_string(&plan.suffix);
                let bare = plan.bare.iter().map(|literal| Literal::string(literal));
                quote! {
                    #rt::count_folded_bare_suffix_literals(bytes, #suffix, &[#(#bare),*])
                }
            }
            Self::Ordinary => {
                if let Some(literals) = &context.independent_literals {
                    let count = emit_independent_literal_count(literals, rt);
                    let optimized = quote! {
                        {
                            #count
                            count(bytes)
                        }
                    };
                    return if optional_affix_count_literals(context.literals).is_some() {
                        emit_optional_affix_count_dispatch(
                            literals,
                            optimized,
                            quote! { set().count(bytes) },
                        )
                    } else {
                        optimized
                    };
                }
                if let Some(terminal) = context.terminal_literal {
                    let short = emit_terminal_literal_count(context.literals, terminal, rt);
                    return quote! {
                        if bytes.len() <= 256 {
                            #short
                        } else {
                            set().count(bytes)
                        }
                    };
                }
                if let Some((class, pair)) = context.paired_class.as_ref() {
                    let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
                    let members = lower_single_class_with(class.clone(), context.opts, &emitter);
                    let count = emit_paired_class_count(members, *pair, rt, &TokenStream::new());
                    return quote! {
                        {
                            #count
                            count(bytes)
                        }
                    };
                }
                if let Some((class, literals)) = context.disjoint_class.as_ref() {
                    let emitter = Emitter::new(rt.clone(), Dir::Forward, 1);
                    let members = if context.disjoint_class_short_only {
                        // Keep new needle values out of the shared counter's constant specialization.
                        let tests = (0u8..128)
                            .filter(|&byte| class.contains(char::from(byte)))
                            .map(|needle| quote! { byte == #needle });
                        quote! {
                            #[inline]
                            pub fn count(bytes: &[u8]) -> usize {
                                bytes.iter().filter(|&&byte| false #(|| (#tests))*).count()
                            }
                        }
                    } else {
                        lower_single_class_with(class.clone(), context.opts, &emitter)
                    };
                    let starts = disjoint_class_literal_starts(class, literals);
                    let count = emit_disjoint_class_literal_count(
                        members,
                        &starts,
                        literals,
                        rt,
                        &TokenStream::new(),
                    );
                    let count = quote! {
                        {
                            #count
                            count(bytes)
                        }
                    };
                    return if context.disjoint_class_short_only {
                        quote! {
                            if bytes.len() <= 256 {
                                #count
                            } else {
                                set().count(bytes)
                            }
                        }
                    } else {
                        count
                    };
                }
                if let Some((starts, continuations)) = context.leading_literals.as_ref() {
                    let short =
                        emit_leading_literal_count(context.literals, starts, continuations, rt);
                    return quote! {
                        if bytes.len() <= 256 {
                            #short
                        } else {
                            set().count(bytes)
                        }
                    };
                }
                if context.ascii_pair {
                    let pairs = context.literals.iter().map(|literal| {
                        let pair = Literal::byte_string(literal.as_bytes());
                        quote! { *#pair }
                    });
                    return quote! {
                        const PAIRS: #rt::AsciiPairSet = #rt::AsciiPairSet::new(&[#(#pairs),*]);
                        PAIRS.count(bytes)
                    };
                }
                if let Some(merged) = context.merged_unicode {
                    let literals = merged.iter().map(|literal| Literal::string(literal));
                    return quote! {
                        MERGED_COUNT_SET
                            .get_or_init(|| #rt::MergedLiteralSet::new(&[#(#literals),*]))
                            .count(bytes)
                    };
                }
                let Some((probe, offset)) = context.folded_probe else {
                    return quote! { set().count(bytes) };
                };
                let probe = Literal::u8_unsuffixed(probe);
                let offset = Literal::usize_unsuffixed(offset);
                let literals = context
                    .literals
                    .iter()
                    .map(|literal| Literal::string(literal));
                quote! {
                    #rt::count_folded_punctuated_literals(
                        bytes,
                        #probe,
                        #offset,
                        &[#(#literals),*],
                    )
                }
            }
        }
    }
}
