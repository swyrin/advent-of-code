use proc_macro::TokenStream;

mod aoc;
mod input;

/// The entry point for everything.
///
/// - Calling `aoc!();` alone is enough.
/// - Its `main` runs `part_one`, then `part_two`, on `input.txt`, skipping a part not written yet.
#[proc_macro]
pub fn aoc(input: TokenStream) -> TokenStream {
    aoc::expand::expand(input.into()).unwrap_or_else(|error| error.into_compile_error()).into()
}

/// Registers a solution function and generates its sample tests.
///
/// - `part_one` and `part_two` run on your input; any other name is a test-only part.
/// - Takes exactly one input type, by value.
/// - Returns a type that implements [`std::fmt::Display`].
/// - Without a return type, `-> impl std::fmt::Display` is filled in.
/// - An optional second parameter, `[Sample { input: "...", expected: "..." }, ...]: _`, is removed
///   and each `Sample` becomes a test.
/// - `_` as that parameter's type stands for `[Sample]`, which can also be written out.
#[proc_macro_attribute]
pub fn part(attribute: TokenStream, item: TokenStream) -> TokenStream {
    aoc::part::expand(attribute.into(), item.into())
        .unwrap_or_else(|error| error.into_compile_error())
        .into()
}

/// If you don't want manual labor of [`aoc_parse`] and [`std::str::FromStr`],
/// please use this inside `#[derive]`.
#[proc_macro_derive(AocInput, attributes(parse))]
pub fn aoc_input(input: TokenStream) -> TokenStream {
    input::expand::expand(input).into()
}
