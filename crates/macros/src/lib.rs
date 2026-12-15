pub use aoc_parse;
#[doc(hidden)]
pub use inventory;
pub use macros_impl::{AocInput, aoc, part};

#[doc(hidden)]
#[derive(Clone, Copy)]
pub struct AocPart {
    pub name: &'static str,
    pub run: fn(&str),
}

inventory::collect!(AocPart);

/// One sample test of a `#[part]`.
///
/// ```ignore
/// #[part]
/// fn part_one(
///     input: Input,
///     [
///         Sample { input: "1 2 3", expected: "6" },
///         Sample { input: "4", expected: "4" },
///     ]: [Sample],
/// ) {
///     ...
/// }
/// ```
///
/// - Write samples as the part's optional second parameter, labelled `[Sample]`.
/// - `#[part]` removes that parameter and turns each `Sample` into a test.
/// - `[]: [Sample]`, or no second parameter at all, means no sample tests.
/// - The part's result is compared with `expected` as text, so any answer works: `"42"`,
///   `"10185,13797"`.
/// - No import needed: `#[part]` brings `Sample` into scope for it.
pub struct Sample {
    /// The sample's puzzle input.
    pub input: &'static str,

    /// The answer the part must give, as text.
    pub expected: &'static str,
}
