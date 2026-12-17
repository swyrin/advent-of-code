use proc_macro2::{Delimiter, Group, Ident, Span, TokenStream};
use quote::{ToTokens, quote};
use syn::parse::{Parse, ParseStream};
use syn::{Attribute, Error, ReturnType, Signature, Type, Visibility};

use crate::aoc::sample::{Sample, is_samples, take_samples};

struct Part {
    attributes: Vec<Attribute>,
    visibility: Visibility,
    signature: Signature,
    body: Group,
}

impl Parse for Part {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let attributes = input.call(Attribute::parse_outer)?;
        let visibility = input.parse()?;
        let signature = input.parse()?;
        let body: Group = input.parse()?;

        if body.delimiter() != Delimiter::Brace {
            return Err(Error::new(body.span(), "expected the function's body"));
        }

        Ok(Self {
            attributes,
            visibility,
            signature,
            body,
        })
    }
}

impl ToTokens for Part {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        for attribute in &self.attributes {
            attribute.to_tokens(tokens);
        }
        self.visibility.to_tokens(tokens);
        self.signature.to_tokens(tokens);
        self.body.to_tokens(tokens);
    }
}

pub fn expand(attribute: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let mut part: Part = match syn::parse2(item.clone()) {
        Ok(part) => part,
        Err(error) => {
            let error = error.into_compile_error();
            return Ok(quote!(#error #item));
        },
    };

    match expand_part(&attribute, &mut part) {
        Ok(tokens) => Ok(tokens),
        Err(error) => {
            let error = error.into_compile_error();
            part.signature.inputs = std::mem::take(&mut part.signature.inputs)
                .into_iter()
                .filter(|input| !is_samples(input))
                .collect();
            blanket_output(&mut part.signature);

            Ok(quote!(#error #part))
        },
    }
}

fn expand_part(attribute: &TokenStream, part: &mut Part) -> syn::Result<TokenStream> {
    if !attribute.is_empty() {
        return Err(Error::new_spanned(attribute, "#[part] does not accept arguments"));
    }

    let (samples, label) = take_samples(&mut part.signature)?;

    if !matches!(part.signature.ident.to_string().as_str(), "part_one" | "part_two") {
        return Err(Error::new_spanned(
            &part.signature.ident,
            "#[part] functions must be named `part_one` or `part_two`",
        ));
    }

    let input_type = input_type(&part.signature)?;
    blanket_output(&mut part.signature);

    Ok(generate(part, &input_type, samples, label))
}

fn input_type(signature: &Signature) -> syn::Result<TokenStream> {
    let missing = || {
        Error::new(
            signature.paren_token.span.join(),
            "#[part] functions take one input parameter, like `input: Input`",
        )
    };

    let (Some(input @ syn::FnArg::Typed(argument)), 1, None) =
        (signature.inputs.first(), signature.inputs.len(), &signature.variadic)
    else {
        return Err(missing());
    };

    if is_samples(input) {
        return Err(missing());
    }

    match argument.ty.as_ref() {
        Type::Reference(_) => {
            Err(Error::new_spanned(&argument.ty, "#[part] input type must be owned"))
        },
        input_type => Ok(input_type.to_token_stream()),
    }
}

fn blanket_output(signature: &mut Signature) {
    if matches!(signature.output, ReturnType::Default) {
        signature.output = syn::parse_quote!(-> impl ::std::fmt::Display);
    }
}

fn generate(
    part: &Part,
    input_type: &TokenStream,
    samples: Vec<Sample>,
    label: Option<Type>,
) -> TokenStream {
    let function_name = &part.signature.ident;
    let function_name_string = function_name.to_string();

    let tests = samples.into_iter().enumerate().map(|(index, sample)| {
        let test_name = Ident::new(&format!("sample_{index}"), Span::call_site());
        let sample = sample.literal;

        quote! {
            #[test]
            fn #test_name() {
                let sample = #sample;
                let input = ::macros::__parse_input::<#input_type>(sample.input, "sample input");

                assert_eq!(
                    ::std::string::ToString::to_string(&#function_name(input)),
                    sample.expected,
                    "Sample failed for {}",
                    #function_name_string,
                );
            }
        }
    });
    let tests = tests.collect::<Vec<_>>();

    let tests = (!tests.is_empty()).then(|| {
        quote! {
            #[cfg(test)]
            mod #function_name {
                use super::*;

                #(#tests)*
            }
        }
    });

    let label = label.map(|label| {
        quote! {
            const _: () = {
                #[allow(unused_imports)]
                use ::macros::Sample;

                #[allow(dead_code)]
                type Label = #label;
            };
        }
    });

    let runner_name = Ident::new(
        &format!("__AOC_{}", function_name.to_string().to_uppercase()),
        Span::call_site(),
    );
    let what = format!("input.txt for {function_name}");

    quote! {
        #[allow(clippy::needless_pass_by_value)]
        #part

        #[doc(hidden)]
        const #runner_name: ::std::option::Option<fn(&str) -> ::std::string::String> =
            ::std::option::Option::Some(|content| {
                let input = ::macros::__parse_input::<#input_type>(content, #what);

                ::std::string::ToString::to_string(&#function_name(input))
            });

        #label

        #tests
    }
}

#[cfg(test)]
mod tests {
    use quote::quote;

    use super::*;

    fn expanded(item: TokenStream) -> String {
        expand(quote! {}, item).unwrap().to_string()
    }

    #[test]
    fn expands_a_part() {
        let output = expanded(quote! {
            fn part_one(input: Input, [Sample { input: SAMPLE, expected: "3" }, Sample { input: "4", expected: "4" }]: [Sample]) {
                input.value
            }
        });

        assert!(output.contains("const __AOC_PART_ONE"));
        assert!(output.contains("fn part_one (input : Input)"), "the samples should be gone");
        assert!(output.contains("-> impl :: std :: fmt :: Display"));
        assert!(output.contains("sample_0") && output.contains("sample_1"));
        assert!(output.contains("type Label = [Sample]"));

        let tests = output.find("mod part_one").unwrap();
        let sample = output.find("Sample { input : SAMPLE , expected : \"3\" }").unwrap();
        assert!(sample > tests, "the samples should only appear in the tests");

        let single = expanded(
            quote! { fn part_one(input: Input, Sample { input: "1", expected: "1" }: Sample) { 1 } },
        );
        assert!(single.contains("sample_0"));

        let empty = expanded(quote! { fn part_one(input: Input, []: [Sample]) -> u64 { 1 } });
        assert!(empty.contains("-> u64") && !empty.contains("Display"));
        assert!(!empty.contains("mod part_one") && !empty.contains("cfg (test)"));
    }

    #[test]
    fn keeps_unfinished_and_unusual_functions() {
        let halfway = expanded(quote! { fn part_one(input: Input) { input. } });
        assert!(!halfway.contains("compile_error") && halfway.contains("{ input . }"));

        let broken = expanded(quote! { fn part_one(input: ) { 1 } });
        assert!(broken.contains("compile_error") && broken.contains("fn part_one"));

        for function in [
            quote! { const fn part_one(input: Input) -> u64 { input.value } },
            quote! { async fn part_one(input: Input) -> u64 { input.value } },
            quote! { unsafe fn part_one(input: Input) -> u64 { input.value } },
            quote! { extern "C" fn part_one(input: Input) -> u64 { input.value } },
            quote! { fn part_one<T>(input: Input) -> u64 { input.value } },
            quote! { fn part_one(input: Input) -> () {} },
        ] {
            assert!(!expanded(function).contains("compile_error"));
        }
    }

    #[test]
    fn rejects_bad_parts() {
        let sample = "expected `Sample { input: ..., expected: ... }`";

        for (attribute, function, message) in [
            (quote! {}, quote! { fn part_one() { 1 } }, "`input: Input`"),
            (
                quote! {},
                quote! { fn part_one([Sample { input: "1", expected: "1" }]: [Sample]) { 1 } },
                "`input: Input`",
            ),
            (
                quote! {},
                quote! { fn full_sample_test(input: Input) { 1 } },
                "must be named `part_one` or `part_two`",
            ),
            (
                quote! {},
                quote! { fn part_one(input: Input, [Sample { input: "1", .. }]: [Sample]) { 1 } },
                sample,
            ),
            (
                quote! {},
                quote! { fn part_one(input: Input, [Other { input: "1", expected: "1" }]: [Sample]) { 1 } },
                sample,
            ),
            (quote! {}, quote! { fn part_one(input: Input, [("1", "1")]: [Sample]) { 1 } }, sample),
            (
                quote! {},
                quote! { fn part_one(input: Input, extra: usize) { 1 } },
                "take one input parameter",
            ),
            (quote! {}, quote! { fn part_one(input: &Input) { 1 } }, "input type must be owned"),
            (
                quote! {},
                quote! { fn part_one(input: &mut Input) { 1 } },
                "input type must be owned",
            ),
            (quote! { 1 }, quote! { fn part_one(input: Input) { 1 } }, "does not accept arguments"),
        ] {
            let output = expand(attribute, function).unwrap().to_string();

            assert!(output.contains("compile_error") && output.contains(message), "{output}");
            assert!(output.contains("fn "), "the function should be kept: {output}");
            assert!(
                !output.contains(": [Sample]"),
                "no samples parameter should be left: {output}"
            );
        }
    }
}
