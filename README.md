# My Advent of Code archives

This repository is my Advent of Code solutions, hopefully in Rust.

## What's inside?

- `calendars/advent_[year]/day_[day].rs` - Submissions.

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
> If reading is not something you can do, there exists the "Minimum working code" at the bottom of this page

### Input struct definition

A normal Rust struct with mandatory [`impl std::str::FromStr`](https://doc.rust-lang.org/std/str/trait.FromStr.html),
enforced by `#[part]`-ed functions.

> [!NOTE]
> You should consider using [`aoc_parse`](https://lib.rs/crates/aoc-parse) to speed up the process of input parsing.

```rust
struct Input {
    dots: Vec<Point>,
    folds: Vec<Fold>,
}

impl FromStr for Input {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        parse!(text,
            dots:section(lines(x:u32 "," y:u32 => Point { x, y }))
            folds:section(lines(...))
                => Self { dots, folds }
        )
    }
}
```

### Program definition

There exists `aoc!` macro for you to not having to write `fn main()` boilerplates (file reading, part function calling)

> [!CAUTION]
> `#[part]`-ed functions must have the name `part_one` or `part_two`, or else it will be a compilation error.

Each `#[part]` function must take ONE, OWNED type that satisfy
[`impl std::str::FromStr`](https://doc.rust-lang.org/std/str/trait.FromStr.html).

And in turn:

- `-> impl std::fmt::Display` is waived in the declaration.
- Support for sample test is provided as the "fake argument" after the `input`.

### Imports

To speed up development, `aoc!()` implicitly `use` these following crates from "prelude":

- `aoc_prelude::*`
- `aoc_parse::prelude::aoc_parse`
- `aoc_parse::ParseError`
- `std::str::FromStr`
- `macros::{part, Sample, parse, parser}`

### Minimum working code

```rust
struct Input {
    numbers: Vec<u32>,
}

impl FromStr for Input {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        parse!(text, numbers:line(repeat_sep(u32, " ")) => Self { numbers })
    }
}

macros::aoc!();

#[part]
fn part_one(
    input: Input,
    [
        Sample { input: "1 2", expected: "1" },
        Sample { input: "2 3", expected: "2" },
    ]: _,
) {
    input.numbers[0]
}

#[part]
fn part_two(input: Input) {
    input.numbers.len()
}
```
