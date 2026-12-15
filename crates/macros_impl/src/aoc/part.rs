use proc_macro2::{Delimiter, Group, Ident, Span, TokenStream};
use quote::{ToTokens, quote};
use syn::parse::{Parse, ParseStream};
use syn::{Attribute, Error, FnArg, ReturnType, Signature, Type, Visibility};

use crate::aoc::sample::{Sample, take_samples};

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
                .filter(|input| !matches!(input, FnArg::Typed(typed) if matches!(*typed.ty, Type::Infer(_))))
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

    let (Some(syn::FnArg::Typed(argument)), 1, None) =
        (signature.inputs.first(), signature.inputs.len(), &signature.variadic)
    else {
        return Err(missing());
    };

    match argument.ty.as_ref() {
        Type::Infer(_) => Err(missing()),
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

    fn rejected(attribute: TokenStream, item: TokenStream) -> String {
        let output = expand(attribute, item).unwrap().to_string();

        assert!(output.contains("compile_error"), "{output}");
        assert!(output.contains("fn "), "the function should be kept: {output}");
        assert!(!output.contains(": _"), "no `_` parameter should be left: {output}");

        output
    }

    #[test]
    fn generates_registration_and_sample_tests() {
        let output = expand(quote! {}, quote! {
            fn part_one(
                Input { value }: Input,
                [
                    Sample { input: "1", expected: "1" },
                    Sample { input: "2", expected: "2" },
                ]: [Sample],
            ) -> impl std::fmt::Display {
                value
            }
        })
        .unwrap()
        .to_string();

        assert!(output.contains("const __AOC_PART_ONE"));
        assert!(output.contains("sample_0"));
        assert!(output.contains("sample_1"));
    }

    #[test]
    fn moves_parameter_samples_into_tests() {
        let output = expand(quote! {}, quote! {
            fn part_one(input: Input, [Sample { input: SAMPLE, expected: "3" }]: [Sample]) {
                input.value
            }
        })
        .unwrap()
        .to_string();

        let tests = output.find("mod part_one").unwrap();
        let sample = output.find("Sample { input : SAMPLE , expected : \"3\" }").unwrap();

        assert!(sample > tests, "the sample should only appear in the tests");
        assert!(output.contains("fn part_one (input : Input)"), "the parameter should be gone");
        assert!(output.contains("use :: macros :: Sample"));
        assert!(output.contains("type Label = [Sample]"));
    }

    #[test]
    fn accepts_a_single_sample_and_an_empty_list() {
        let single = expand(quote! {}, quote! {
            fn part_one(input: Input, Sample { input: "1", expected: "1" }: Sample) {
                input.value
            }
        })
        .unwrap()
        .to_string();

        let empty = expand(quote! {}, quote! {
            fn part_one(input: Input, []: [Sample]) {
                input.value
            }
        })
        .unwrap()
        .to_string();

        assert!(single.contains("sample_0"));
        assert!(!empty.contains("sample_0"));
        assert!(empty.contains("fn part_one (input : Input)"));
    }

    #[test]
    fn blankets_an_inferred_samples_label() {
        let output = expand(quote! {}, quote! {
            fn part_one(input: Input, [Sample { input: "1", expected: "1" }]: _) {
                input.value
            }
        })
        .unwrap()
        .to_string();

        assert!(output.contains("sample_0"));
        assert!(output.contains("fn part_one (input : Input)"));
        assert!(!output.contains("type Label"), "`_` must not reach the expansion as a type");
    }

    #[test]
    fn a_part_without_input_is_an_error() {
        for function in [
            quote! { fn part_one() { 1 } },
            quote! { fn part_one([Sample { input: "1", expected: "1" }]: _) { 1 } },
        ] {
            let error = rejected(quote! {}, function);

            assert!(error.contains("`input: Input`"), "{error}");
        }
    }

    #[test]
    fn expands_a_body_halfway_typed() {
        let output =
            expand(quote! {}, quote! { fn part_one(input: Input) { input. } }).unwrap().to_string();

        assert!(!output.contains("compile_error"), "{output}");
        assert!(output.contains("{ input . }"));
        assert!(output.contains("const __AOC_PART_ONE"));
    }

    #[test]
    fn keeps_a_function_whose_signature_does_not_parse() {
        let output = expand(quote! {}, quote! { fn part_one(input: ) { 1 } }).unwrap().to_string();

        assert!(output.contains("compile_error"));
        assert!(output.contains("fn part_one"));
    }

    #[test]
    fn leaves_out_the_tests_without_samples() {
        let output = expand(quote! {}, quote! { fn part_one(input: Input, []: _) { 1 } })
            .unwrap()
            .to_string();

        assert!(!output.contains("mod part_one"), "{output}");
        assert!(!output.contains("cfg (test)"), "{output}");
    }

    #[test]
    fn rejects_other_part_names() {
        let error = rejected(quote! {}, quote! {
            fn full_sample_test(input: Input, [Sample { input: "1", expected: "1" }]: _) {
                input.value
            }
        });

        assert!(error.contains("must be named `part_one` or `part_two`"));
    }

    #[test]
    fn rejects_anything_but_a_whole_sample() {
        for sample in [
            quote! { Sample { input: "1", .. } },
            quote! { Other { input: "1", expected: "1" } },
            quote! { ("1", "1") },
        ] {
            let error = rejected(quote! {}, quote! {
                fn part_one(input: Input, [#sample]: [Sample]) {
                    input.value
                }
            });

            assert!(error.contains("expected `Sample { input: ..., expected: ... }`"), "{error}");
        }
    }

    #[test]
    fn blankets_missing_return_with_display() {
        let output = expand(quote! {}, quote! {
            fn part_one(input: Input) {
                input.value
            }
        })
        .unwrap()
        .to_string();

        assert!(output.contains("-> impl :: std :: fmt :: Display"));
    }

    #[test]
    fn keeps_explicit_return() {
        let output = expand(quote! {}, quote! {
            fn part_one(input: Input) -> u64 {
                input.value
            }
        })
        .unwrap()
        .to_string();

        assert!(output.contains("-> u64"));
        assert!(!output.contains("-> impl :: std :: fmt :: Display"));
    }

    #[test]
    fn leaves_the_rest_of_the_signature_alone() {
        for function in [
            quote! { const fn part_one(input: Input) -> u64 { input.value } },
            quote! { async fn part_one(input: Input) -> u64 { input.value } },
            quote! { unsafe fn part_one(input: Input) -> u64 { input.value } },
            quote! { extern "C" fn part_one(input: Input) -> u64 { input.value } },
            quote! { fn part_one<T>(input: Input) -> u64 { input.value } },
            quote! { fn part_one(input: Input) -> () {} },
        ] {
            assert!(expand(quote! {}, function).is_ok());
        }
    }

    #[test]
    fn rejects_extra_parameter() {
        let error = rejected(quote! {}, quote! {
            fn part_one(input: Input, extra: usize) {
                input.value
            }
        });

        assert!(error.contains("take one input parameter"));
    }

    #[test]
    fn rejects_shared_reference() {
        let error = rejected(quote! {}, quote! {
            fn part_one(input: &Input) {
                input.value
            }
        });

        assert!(error.contains("input type must be owned"));
    }

    #[test]
    fn rejects_mutable_reference() {
        let error = rejected(quote! {}, quote! {
            fn part_one(input: &mut Input) {
                input.value
            }
        });

        assert!(error.contains("input type must be owned"));
    }

    #[test]
    fn rejects_attribute_arguments() {
        let error = rejected(quote! { 1 }, quote! {
            fn part_one(input: Input) {
                input.value
            }
        });

        assert!(error.contains("does not accept arguments"));
    }
}
