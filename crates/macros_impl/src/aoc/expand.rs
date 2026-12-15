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
        #[allow(unused_imports)]
        use ::macros::scope::*;

        #[doc(hidden)]
        #[allow(dead_code)]
        mod __aoc_missing {
            pub const __AOC_PART_ONE: ::std::option::Option<fn(&str) -> ::std::string::String> =
                ::std::option::Option::None;
            pub const __AOC_PART_TWO: ::std::option::Option<fn(&str) -> ::std::string::String> =
                ::std::option::Option::None;
        }

        #[allow(unused_imports)]
        use self::__aoc_missing::*;

        fn main() {
            let parts = [("part_one", __AOC_PART_ONE), ("part_two", __AOC_PART_TWO)];

            if parts.iter().all(|(_, run)| run.is_none()) {
                return;
            }

            let content = ::std::fs::read_to_string("input.txt").expect("No input.txt file");

            for (name, run) in parts {
                if let ::std::option::Option::Some(run) = run {
                    println!("Result of {name}: {}", run(&content));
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
        assert!(output.contains("__AOC_PART_TWO"));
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
