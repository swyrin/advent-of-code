use proc_macro2::{Span, TokenStream};
use syn::spanned::Spanned;
use syn::{Attribute, Result, parse_quote};

pub(crate) const SAMPLE_MARKER: &str = "__aoc_part_sample";

/// A `#[sample(input: ..., expected: ...)]` of an Advent of Code part.
///
/// The arguments are kept as written and placed inside a `::macros::Sample { ... }` literal,
/// so the compiler and IDE treat them as that struct's fields.
pub struct Sample {
    /// The fields, as written inside `#[sample(...)]`.
    pub fields: TokenStream,

    /// The span of the whole attribute, for errors about the literal as a whole.
    pub span: Span,
}

pub fn mark_for_expansion(attrs: &mut Vec<Attribute>) {
    let original = std::mem::take(attrs);
    let marker = syn::Ident::new(SAMPLE_MARKER, proc_macro2::Span::call_site());

    *attrs = original
        .into_iter()
        .flat_map(|attr| {
            if attr.path().is_ident("sample") {
                vec![attr, parse_quote!(#[#marker])]
            } else {
                vec![attr]
            }
        })
        .collect();
}

/// Collect sample tests.
pub fn extract_samples(attrs: &[Attribute]) -> Result<Vec<Sample>> {
    let mut samples = Vec::new();

    for attr in attrs.iter() {
        if attr.path().is_ident("sample") {
            samples.push(Sample {
                fields: attr.meta.require_list()?.tokens.clone(),
                span: attr.span(),
            });
        }
    }

    Ok(samples)
}
