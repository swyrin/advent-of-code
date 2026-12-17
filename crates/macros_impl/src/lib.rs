use proc_macro::TokenStream;

mod aoc;

/// A day in Advent of Code.
#[proc_macro]
pub fn aoc(input: TokenStream) -> TokenStream {
    aoc::expand::expand(input.into()).unwrap_or_else(|error| error.into_compile_error()).into()
}

/// A part of day in Advent of Code.
#[proc_macro_attribute]
pub fn part(attribute: TokenStream, item: TokenStream) -> TokenStream {
    aoc::part::expand(attribute.into(), item.into())
        .unwrap_or_else(|error| error.into_compile_error())
        .into()
}
