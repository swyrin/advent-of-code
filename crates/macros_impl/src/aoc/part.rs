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

/// The part's input type. Everything else about the function is left to the compiler.
fn input_type(function: &ItemFn) -> syn::Result<Type> {
    let signature = &function.sig;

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

    // The label is not checked, but keeping its tokens in the expansion lets the IDE complete
    // `Sample` there and hover over it or jump to it.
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

    // Only `part_one` and `part_two` run on your input: their runner replaces the do-nothing one of
    // the same name that `aoc!()` imports through a glob. Any other name is a test-only part.
    let runner = if matches!(function_name_string.as_str(), "part_one" | "part_two") {
        let runner_name = Ident::new(&format!("__aoc_run_{function_name}"), Span::call_site());

        quote! {
            #[doc(hidden)]
            fn #runner_name(content: &str) -> ::std::option::Option<::std::string::String> {
                fn answer<T: ::std::fmt::Display>(result: T) -> ::std::string::String {
                    result.to_string()
                }

                let input: #input_type = content.parse().unwrap_or_else(|_| {
                    panic!("Failed to parse input.txt for {}", #function_name_string)
                });

                ::std::option::Option::Some(answer(#function_name(input)))
            }
        }
    } else {
        quote! {}
    };

    // A test-only part is not called outside the tests.
    let test_only = runner.is_empty().then(|| quote!(#[cfg_attr(not(test), allow(dead_code))]));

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
        // `#[part]` requires the input by value, so this lint cannot be acted on.
        #[allow(clippy::needless_pass_by_value)]
        #test_only
        #function

        #runner

        #[doc(hidden)]
        mod #support_name {
            use super::*;

            #label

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
                ]: [Sample],
            ) -> impl std::fmt::Display {
                value
            }
        })
        .unwrap()
        .to_string();

        assert!(output.contains("fn __aoc_run_part_one (content : & str)"));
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

        let tests = output.find("mod tests").unwrap();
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
    fn other_names_are_test_only() {
        let output = expand(quote! {}, quote! {
            fn full_sample_test(input: Input, [Sample { input: "1", expected: "1" }]: _) {
                input.value
            }
        })
        .unwrap()
        .to_string();

        assert!(output.contains("sample_0"));
        assert!(!output.contains("__aoc_run_"), "only part_one and part_two run on the input");
        assert!(output.contains("allow (dead_code)"));
    }

    #[test]
    fn rejects_rest_in_sample() {
        let error = expand(quote! {}, quote! {
            fn part_one(input: Input, [Sample { input: "1", .. }]: [Sample]) {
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
