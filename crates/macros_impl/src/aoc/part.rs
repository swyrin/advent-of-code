use proc_macro2::{Ident, Span, TokenStream};
use quote::quote;
use syn::{Error, ItemFn, ReturnType, Type};

use crate::aoc::sample::{Sample, take_samples};

pub fn expand(attribute: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    if !attribute.is_empty() {
        return Err(Error::new(Span::call_site(), "#[part] does not accept arguments"));
    }

    let mut function: ItemFn = syn::parse2(item)?;
    let (samples, label) = take_samples(&mut function.sig)?;
    let input_type = input_type(&function)?;
    blanket_output(&mut function);

    Ok(generate(function, input_type, samples, label))
}

fn input_type(function: &ItemFn) -> syn::Result<Type> {
    let signature = &function.sig;

    if signature.constness.is_some() {
        return Err(Error::new_spanned(signature, "#[part] functions cannot be const"));
    }

    if signature.asyncness.is_some() {
        return Err(Error::new_spanned(signature, "#[part] functions cannot be async"));
    }

    if matches!(signature.safety, syn::Safety::Unsafe(_)) {
        return Err(Error::new_spanned(signature, "#[part] functions cannot be unsafe"));
    }

    if signature.abi.is_some() {
        return Err(Error::new_spanned(signature, "#[part] functions cannot use an ABI"));
    }

    if !signature.generics.params.is_empty() {
        return Err(Error::new_spanned(signature, "#[part] functions cannot be generic"));
    }

    if matches!(
        &signature.output,
        ReturnType::Type(_, output) if matches!(output.as_ref(), Type::Tuple(tuple) if tuple.elems.is_empty())
    ) {
        return Err(Error::new_spanned(
            &signature.output,
            "#[part] functions must return a type that implements the `std::fmt::Display` trait",
        ));
    }

    let (Some(syn::FnArg::Typed(argument)), 1, None) =
        (signature.inputs.first(), signature.inputs.len(), &signature.variadic)
    else {
        return Err(Error::new(
            signature.paren_token.span.join(),
            "#[part] functions must accept exactly one input type",
        ));
    };

    if matches!(argument.ty.as_ref(), Type::Reference(_)) {
        return Err(Error::new_spanned(&argument.ty, "#[part] input type must be owned"));
    }

    Ok(*argument.ty.clone())
}

/// Auto-return `impl std::fmt::Display` if I am too lazy.
fn blanket_output(function: &mut ItemFn) {
    if matches!(function.sig.output, ReturnType::Default) {
        function.sig.output = syn::parse_quote!(-> impl ::std::fmt::Display);
    }
}

fn generate(
    function: ItemFn,
    input_type: Type,
    samples: Vec<Sample>,
    label: Option<Type>,
) -> TokenStream {
    let function_name = &function.sig.ident;
    let function_name_string = function_name.to_string();
    let support_name = Ident::new(&format!("__aoc_{function_name}"), Span::call_site());

    let tests = samples
        .into_iter()
        .enumerate()
        .map(|(index, sample)| {
            let test_name = Ident::new(&format!("sample_{index}"), Span::call_site());

            let Sample {
                literal: sample,
            } = sample;

            quote! {
                #[test]
                fn #test_name() {
                    let sample = #sample;

                    let input: #input_type = sample
                        .input
                        .parse()
                        .unwrap_or_else(|_| panic!("Failed to parse sample input"));

                    let actual = #function_name(input);

                    assert_eq!(
                        actual.to_string(),
                        sample.expected,
                        "Sample failed for {}",
                        #function_name_string,
                    );
                }
            }
        })
        .collect::<Vec<_>>();

    // The label must be `Samples`. Checking it in real code keeps the user's tokens in the
    // expansion, so the IDE completes `Samples` there and can hover over it or jump to it.
    let label_check = label.map(|label| {
        quote! {
            const _: () = {
                #[allow(unused_imports)]
                use ::macros::Samples;

                const fn is_samples<T: ::macros::IsSamples + ?Sized>() {}

                is_samples::<#label>();
            };
        }
    });

    let test_module = if tests.is_empty() {
        quote! {
            #[cfg(test)]
            mod tests {}
        }
    } else {
        quote! {
            #[cfg(test)]
            mod tests {
                use super::*;

                #(#tests)*
            }
        }
    };

    quote! {
        #[forbid(unsafe_code)]
        // `#[part]` requires the input by value, so this lint cannot be acted on.
        #[allow(clippy::needless_pass_by_value)]
        #function

        #[doc(hidden)]
        mod #support_name {
            use super::*;

            #label_check

            fn __aoc_assert_display<T: ::std::fmt::Display>(_: &T) {}

            fn run(content: &str) {
                let input: #input_type = content.parse().unwrap_or_else(|_| {
                    panic!("Failed to parse input.txt for {}", #function_name_string)
                });

                let result = super::#function_name(input);

                __aoc_assert_display(&result);
                println!("Result of {}: {}", #function_name_string, result);
            }

            ::macros::inventory::submit! {
                ::macros::AocPart {
                    name: #function_name_string,
                    run,
                }
            }

            #test_module
        }
    }
}

#[cfg(test)]
mod tests {
    use quote::quote;

    use super::*;

    #[test]
    fn generates_registration_and_sample_tests() {
        let output = expand(quote! {}, quote! {
            fn part_one(
                Input { value }: Input,
                [
                    Sample { input: "1", expected: "1" },
                    Sample { input: "2", expected: "2" },
                ]: Samples,
            ) -> impl std::fmt::Display {
                value
            }
        })
        .unwrap()
        .to_string();

        assert!(output.contains("inventory :: submit"));
        assert!(output.contains("sample_0"));
        assert!(output.contains("sample_1"));
        assert!(output.contains("__aoc_assert_display"));
    }

    #[test]
    fn moves_parameter_samples_into_tests() {
        let output = expand(quote! {}, quote! {
            fn part_one(input: Input, [Sample { input: SAMPLE, expected: "3" }]: Samples) {
                input.value
            }
        })
        .unwrap()
        .to_string();

        let tests = output.find("mod tests").unwrap();
        let sample = output.find("Sample { input : SAMPLE , expected : \"3\" }").unwrap();

        assert!(sample > tests, "the sample should only appear in the tests");
        assert!(output.contains("fn part_one (input : Input)"), "the parameter should be gone");
        assert!(output.contains("use :: macros :: Sample"));
        assert!(output.contains("is_samples :: < Samples >"));
    }

    #[test]
    fn accepts_a_single_sample_and_an_empty_list() {
        let single = expand(quote! {}, quote! {
            fn part_one(input: Input, Sample { input: "1", expected: "1" }: Samples) {
                input.value
            }
        })
        .unwrap()
        .to_string();

        let empty = expand(quote! {}, quote! {
            fn part_one(input: Input, []: Samples) {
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
    fn rejects_inferred_label() {
        let error = expand(quote! {}, quote! {
            fn part_one(input: Input, []: _) {
                input.value
            }
        })
        .unwrap_err();

        assert!(error.to_string().contains("label the samples parameter `Samples`"));
    }

    #[test]
    fn rejects_rest_in_sample() {
        let error = expand(quote! {}, quote! {
            fn part_one(input: Input, [Sample { input: "1", .. }]: Samples) {
                input.value
            }
        })
        .unwrap_err();

        assert!(error.to_string().contains("so `..` is not allowed"));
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
    fn rejects_unit_return() {
        let error = expand(quote! {}, quote! {
            fn part_one(input: Input) -> () {}
        })
        .unwrap_err();

        assert!(
            error
                .to_string()
                .contains("must return a type that implements the `std::fmt::Display` trait")
        );
    }

    #[test]
    fn rejects_extra_parameter() {
        let error = expand(quote! {}, quote! {
            fn part_one(input: Input, extra: usize) {
                input.value
            }
        })
        .unwrap_err();

        assert!(error.to_string().contains("exactly one input type"));
    }

    #[test]
    fn rejects_shared_reference() {
        let error = expand(quote! {}, quote! {
            fn part_one(input: &Input) {
                input.value
            }
        })
        .unwrap_err();

        assert!(error.to_string().contains("input type must be owned"));
    }

    #[test]
    fn rejects_mutable_reference() {
        let error = expand(quote! {}, quote! {
            fn part_one(input: &mut Input) {
                input.value
            }
        })
        .unwrap_err();

        assert!(error.to_string().contains("input type must be owned"));
    }

    #[test]
    fn rejects_attribute_arguments() {
        let error = expand(quote! { 1 }, quote! {
            fn part_one(input: Input) {
                input.value
            }
        })
        .unwrap_err();

        assert!(error.to_string().contains("does not accept arguments"));
    }
}
