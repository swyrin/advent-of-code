pub use aoc_parse;
#[doc(hidden)]
pub use inventory;
pub use macros_impl::{AocInput, aoc, part, sample};

#[doc(hidden)]
#[derive(Clone, Copy)]
pub struct AocPart {
    pub name: &'static str,
    pub run: fn(&str),
}

inventory::collect!(AocPart);

/// One sample test of a `#[part]`, written as `#[sample(input: ..., expected: ...)]`.
///
/// The attribute's arguments become the fields of this struct, so the IDE can complete them
/// and the compiler checks their types.
pub struct Sample<E: std::fmt::Display> {
    /// The sample's puzzle input.
    pub input: &'static str,

    /// The answer the part must give, compared through `Display`.
    pub expected: E,
}
