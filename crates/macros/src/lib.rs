pub use aoc_parse;
pub use macros_impl::{aoc, part};

#[doc(hidden)]
pub mod scope {
    pub use std::str::FromStr;

    pub use aoc_parse::prelude::*;
    pub use aoc_parse::{ParseError, parser};
    pub use kitchensink::*;

    pub use crate::{Sample, part};
}

#[doc(hidden)]
#[diagnostic::on_unimplemented(
    message = "`{Self}` must implement `FromStr` to be a `#[part]`'s input",
    label = "no `impl FromStr for {Self}`"
)]
pub trait PartInput: std::str::FromStr<Err: std::fmt::Display> {}

impl<T: std::str::FromStr<Err: std::fmt::Display>> PartInput for T {}

#[doc(hidden)]
#[track_caller]
pub fn __parse_input<T: PartInput>(text: &str, what: &str) -> T {
    match text.parse() {
        Ok(input) => input,
        Err(error) => panic!("Failed to parse {what}: {error}"),
    }
}

/// Eric's sample test. Disregarded when `cfg(not(test))` satisfies.
pub struct Sample {
    /// Sample input.
    pub input: &'static str,

    /// Sample output.
    pub expected: &'static str,
}
