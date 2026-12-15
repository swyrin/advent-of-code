use proc_macro2::{TokenStream, TokenTree};
use quote::quote;
use syn::{Error, FnArg, Pat, Signature, Type};

/// A sample test of an Advent of Code part, as an expression of type `macros::Sample`.
pub struct Sample {
    /// The `Sample { ... }` expression, with the user's tokens and spans kept.
    pub literal: TokenStream,
}

/// Take the samples out of a second parameter, then remove that parameter.
///
/// `fn part_one(input: Input, [Sample { input: "...", expected: "..." }]: _)`
///
/// Literals are valid patterns, so this is plain Rust that the IDE completes and rustfmt formats.
pub fn take_samples(signature: &mut Signature) -> syn::Result<(Vec<Sample>, Option<Type>)> {
    let looks_like_samples = signature.inputs.len() == 2
        && matches!(
            signature.inputs.last(),
            Some(FnArg::Typed(argument)) if matches!(argument.pat.as_ref(), Pat::Slice(_) | Pat::Struct(_))
        );

    if !looks_like_samples {
        return Ok((Vec::new(), None));
    }

    let mut inputs = std::mem::take(&mut signature.inputs).into_iter().collect::<Vec<_>>();
    let samples = inputs.pop().unwrap();
    signature.inputs = inputs.into_iter().collect();

    let FnArg::Typed(samples) = samples else {
        return Err(Error::new_spanned(samples, "expected `[Sample { ... }, ...]: _`"));
    };

    // `_` stands for `[Sample]`, the way a missing return type stands for `impl Display`.
    let label = match *samples.ty {
        Type::Infer(_) => None,
        label => Some(label),
    };

    let patterns = match *samples.pat {
        Pat::Slice(slice) => slice.elems.into_iter().collect::<Vec<_>>(),
        pattern => vec![pattern],
    };

    let samples = patterns
        .into_iter()
        .map(|pattern| {
            let is_sample = matches!(
                &pattern,
                Pat::Struct(literal) if literal.path.segments.last().is_some_and(|segment| segment.ident == "Sample")
            );

            if !is_sample {
                return Err(Error::new_spanned(pattern, "expected `Sample { input: ..., expected: ... }`"));
            }

            let literal = pattern_to_expression(quote! { #pattern })?;

            Ok(Sample {
                literal: quote! { { use ::macros::Sample; #literal } },
            })
        })
        .collect::<syn::Result<Vec<_>>>()?;

    Ok((samples, label))
}

/// Turn a `Sample { ... }` pattern into the matching expression.
///
/// The tokens are the same, so every span still points at the source and the IDE maps the
/// fields back to it. Only `..` is refused: a sample needs both of its fields.
fn pattern_to_expression(pattern: TokenStream) -> syn::Result<TokenStream> {
    for token in pattern.clone() {
        let TokenTree::Group(fields) = token else {
            continue;
        };

        let mut fields = fields.stream().into_iter().peekable();

        while let Some(token) = fields.next() {
            if let (TokenTree::Punct(first), Some(TokenTree::Punct(second))) =
                (&token, fields.peek())
                && first.as_char() == '.'
                && second.as_char() == '.'
            {
                return Err(Error::new(
                    first.span(),
                    "a sample needs both `input` and `expected`, so `..` is not allowed",
                ));
            }
        }
    }

    Ok(pattern)
}
