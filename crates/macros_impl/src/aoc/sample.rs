use proc_macro2::TokenStream;
use quote::quote;
use syn::{Error, FnArg, Pat, Path, Signature, Type};

/// One sample of a `#[part]`, taken out of its signature.
pub struct Sample {
    /// The `Sample { input, expected }` pattern, reused as an expression in the sample's test.
    pub literal: TokenStream,
}

pub fn take_samples(signature: &mut Signature) -> syn::Result<(Vec<Sample>, Option<Type>)> {
    if signature.inputs.len() != 2 || !signature.inputs.last().is_some_and(is_samples) {
        return Ok((Vec::new(), None));
    }

    let mut inputs = std::mem::take(&mut signature.inputs).into_iter().collect::<Vec<_>>();
    let samples = inputs.pop().unwrap();
    signature.inputs = inputs.into_iter().collect();

    let FnArg::Typed(samples) = samples else {
        return Err(Error::new_spanned(samples, "expected `[Sample { ... }, ...]: [Sample]`"));
    };

    let label = *samples.ty;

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

    Ok((samples, Some(label)))
}

/// Whether a parameter is written as samples: `[...]: [Sample]` or `Sample { ... }: Sample`.
pub fn is_samples(argument: &FnArg) -> bool {
    let FnArg::Typed(argument) = argument else { return false };

    match argument.pat.as_ref() {
        Pat::Slice(_) => true,
        Pat::Struct(sample) => is_sample(&sample.path),
        _ => false,
    }
}

fn is_sample(path: &Path) -> bool {
    path.segments.last().is_some_and(|segment| segment.ident == "Sample")
}
