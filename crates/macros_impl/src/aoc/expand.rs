use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::Error;

pub fn expand(input: TokenStream) -> syn::Result<TokenStream> {
    if !input.is_empty() {
        return Err(Error::new(
            Span::call_site(),
            "annotate part functions with #[part], not inside aoc!{} macro!",
        ));
    }

    Ok(quote! {
        // A glob, so a `Sample` of your own, or your own import of it, wins without a clash.
        #[allow(unused_imports)]
        use ::macros::scope::*;

        // Do-nothing runners, one per part. A `#[part]` defines its own runner of the same name,
        // which wins over these because they only arrive through a glob, so a part that is not
        // written yet (like day 25's second part) is simply skipped.
        #[doc(hidden)]
        #[allow(dead_code)]
        mod __aoc_missing {
            pub fn __aoc_run_part_one(_: &str) -> ::std::option::Option<::std::string::String> {
                ::std::option::Option::None
            }

            pub fn __aoc_run_part_two(_: &str) -> ::std::option::Option<::std::string::String> {
                ::std::option::Option::None
            }
        }

        #[allow(unused_imports)]
        use self::__aoc_missing::*;

        fn main() {
            let content = ::std::fs::read_to_string("input.txt").expect("No input.txt file");

            let parts: [(&str, fn(&str) -> ::std::option::Option<::std::string::String>); 2] =
                [("part_one", __aoc_run_part_one), ("part_two", __aoc_run_part_two)];

            for (name, run) in parts {
                if let ::std::option::Option::Some(answer) = run(&content) {
                    println!("Result of {name}: {answer}");
                }
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use quote::quote;

    use super::*;

    #[test]
    fn properly_generates_registry_runner() {
        let output = expand(quote!()).unwrap().to_string();

        assert!(output.contains("fn main"));
        assert!(output.contains("__aoc_run_part_two"));
        assert!(output.contains("use :: macros :: scope :: *"), "`Sample` must be in scope");
    }

    #[test]
    fn nonempty_input_errors() {
        let error = expand(quote! {
            fn helper() {}
        })
        .unwrap_err();

        assert!(
            error
                .to_string()
                .contains("annotate part functions with #[part], not inside aoc!{} macro!")
        );
    }
}
