# My Advent of Code archives

This repository is my Advent of Code solutions, hopefully in Rust.

## What's inside?

- `calendars/advent_[year]/day_[day].rs` - Submissions.
- `examples/template.rs` - Scaffold for new submissions.

## Which years are included?

- [ ] 2021 (in-progress)
- [x] 2024 (quited after D14)
- [x] 2025

Below are boring things, you have been warned.

-----------------------

## The manual to use Swyrin-branded macros

> [!WARNING]
> The API isn't stable yet and will change often to fit my taste.

Random things I made for my AoC training in Rust:tm:, and felt like it deserves its own traction.

> [!NOTE]
> If reading is not something you can do, there exists `examples/template.rs`, or the "Minimum working code" at the
> bottom of this page

### Input definition: `AocInput` derive macro

Inspired by [`serde`](https://lib.rs/crates/serde) syntax & powered by [`aoc_parse`](https://lib.rs/crates/aoc-parse)
crate.

> [!WARNING]
> The implementation of this one is VERY ATROCIOUS since AoC input varies a lot, so everything in this macro is just
> whack-a-mole game.
>
> If it doesn't work, perform manual [`impl std::str::FromStr`](https://doc.rust-lang.org/std/str/trait.FromStr.html).

```rust
#[derive(AocInput)]
struct Input {
    #[parse(line(u32+))]
    pub(crate) numbers: Vec<u32>
}
```

### Program definition: `aoc!` & `part` proc macros

You may want to use the `aoc!` macro to not having to write `fn main()`
with `input.txt` reading and processing every time. Its `main` runs `part_one`, then `part_two`,
on your input, skipping whichever is not written yet (like the second part of the last day).

A `#[part]` with any other name is test-only: its samples run under `cargo test`, but it never
runs on your input.

Each `#[part]` function must:

- Take ONE input parameter, by value (no `&`), plus the optional samples parameter.
- Have an input type that [`impl std::str::FromStr`](https://doc.rust-lang.org/std/str/trait.FromStr.html)
  - `#[derive(AocInput)]` will do that one for you.
- Return a value that [`impl std::fmt::Display`](https://doc.rust-lang.org/std/fmt/trait.Display.html)
  - Leave the return type out and `#[part]` fills in `-> impl std::fmt::Display` for you.

Anything else (`const`, `async`, `unsafe`, generics...) is up to the compiler.

Each `#[part]` will:

- Generate a `#[cfg(test)] mod tests`
- Turn its optional second parameter into sample tests in that module:
  `[Sample { input: "...", expected: "..." }, ...]: _`.
  - `_` stands for `[Sample]`, the way a missing return type stands for `impl std::fmt::Display`.
  - `#[part]` removes the parameter, so the function still takes only the input.
  - It is plain Rust, so rust-analyzer completes `input` and `expected`, and rustfmt formats it.
  - The part's result is compared with `expected` as text, so non-numeric answers work too.
  - `[]: _`, or no second parameter, means no sample tests. No import is needed.

### Minimum working code

```rust
use macros::{AocInput, aoc, part};

#[derive(AocInput)]
struct Input {
    #[parse(line(u32+))]
    pub(crate) numbers: Vec<u32>
}

aoc!();

#[part]
fn part_one(
    input: Input,
    [
        Sample { input: "1", expected: "1" },
        Sample { input: "2", expected: "2" },
    ]: _,
) {
    input.numbers[0]
}

#[part]
fn part_two(input: Input) {
    input.numbers.len()
}
```
