pub use aoc_parse;
pub use macros_impl::{aoc, part};

#[doc(hidden)]
pub mod scope {
    pub use std::str::FromStr;

    pub use aoc_parse::ParseError;
    pub use aoc_parse::prelude::aoc_parse;
    pub use aoc_prelude::*;

    pub use crate::{Sample, parse, parser, part};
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

#[macro_export]
macro_rules! parse {
    ($text:expr, $($grammar:tt)*) => {
        $crate::aoc_parse::Parser::parse(&$crate::parser!($($grammar)*), $text)
    };
}

#[macro_export]
macro_rules! parser {
    ($($grammar:tt)*) => {{
        #[allow(unused_imports)]
        use $crate::aoc_parse::prelude::*;

        $crate::aoc_parse::parser!($($grammar)*)
    }};
}

/// Eric's sample test. Disregarded when `cfg(not(test))` satisfies.
pub struct Sample {
    /// Sample input.
    pub input: &'static str,

    /// Sample output.
    pub expected: &'static str,
}
