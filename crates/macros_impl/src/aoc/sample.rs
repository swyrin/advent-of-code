use proc_macro2::TokenStream;
use quote::quote;
use syn::{Error, FnArg, Pat, Path, Signature, Type};

/// One sample of a `#[part]`, taken out of its signature.
pub struct Sample {
    /// The `Sample { input, expected }` pattern, reused as an expression in the sample's test.
    pub literal: TokenStream,
}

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
        .map(|pattern| match &pattern {
            Pat::Struct(sample) if sample.rest.is_none() && is_sample(&sample.path) => Ok(Sample {
                literal: quote! { { use ::macros::Sample; #pattern } },
            }),
            _ => {
                Err(Error::new_spanned(&pattern, "expected `Sample { input: ..., expected: ... }`"))
            },
        })
        .collect::<syn::Result<Vec<_>>>()?;

    Ok((samples, label))
}

fn is_sample(path: &Path) -> bool {
    path.segments.last().is_some_and(|segment| segment.ident == "Sample")
}
