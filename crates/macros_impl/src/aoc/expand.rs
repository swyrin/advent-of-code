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

            // `cargo aoc run` passes the day's input; a bare `cargo run` reads `input.txt`.
            let path = ::std::env::args().nth(1).unwrap_or_else(|| "input.txt".to_owned());

            let content = ::std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("cannot read {path}: {error}"));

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
    fn expands_only_when_empty() {
        let output = expand(quote!()).unwrap().to_string();

        assert!(output.contains("fn main") && output.contains("__AOC_PART_TWO"));
        assert!(output.contains("use :: macros :: scope :: *"), "`Sample` must be in scope");

        let error = expand(quote! { fn helper() {} }).unwrap_err().to_string();
        assert!(error.contains("annotate part functions with #[part], not inside aoc!{} macro!"));
    }
}
