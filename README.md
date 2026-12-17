# My Advent of Code archives

This repository is my Advent of Code submissions in Rust.

## What's inside?

- `crates/*` - cursed collection.
- `calendars/[year]/src/bin/day_[dd].rs` - Submissions.

Below are boring things, you have been warned.

-----------------------

## Cooking a day

`cargo aoc new` + more.

(or `cargo aoc --help`)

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
> You should consider using [`aoc_parse`](https://lib.rs/crates/aoc-parse) to speed up the process of input parsing. However, whatever you are doing inside [`<FromStr>.from_str`](https://doc.rust-lang.org/std/str/trait.FromStr.html#tymethod.from_str) is outside of my concern.

For an input like this one, 2021 day 13's sample:

```text
6,10
0,14
9,10
0,3
10,4
4,11
6,0
6,12
4,1
0,13
10,12
3,4
3,0
8,4
1,10
2,14
8,10
9,0

fold along y=7
fold along x=5
```

```rust
struct Input {
    dots: Vec<Point>,
    folds: Vec<Fold>,
}

impl FromStr for Input {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        parser!(
            dots:section(lines(x:u32 "," y:u32 => Point { x, y }))
            folds:section(lines(...))
                => Self { dots, folds }
        ).parse(text)
    }
}
```

### Program definition

There exists `aoc!` macro for you to not having to write `fn main()` boilerplates (file reading, part function calling)

> [!CAUTION]
> `#[part]`-ed functions must have the name `part_one` or `part_two`, or else it will be a compilation error.

Each `#[part]` function must take ONE, OWNED type that satisfies
[`impl std::str::FromStr`](https://doc.rust-lang.org/std/str/trait.FromStr.html).

And in turn:

- `-> impl std::fmt::Display` is waived in the declaration.
- Support for sample test is provided as the "fake argument" after the `input`.

### Imports

To speed up development, `aoc!()` implicitly `use` these following crates:

- `kitchensink::*`
- [`aoc_parse::prelude::*`](https://docs.rs/aoc-parse/latest/aoc_parse/prelude/index.html)
- [`aoc_parse::ParseError`](https://docs.rs/aoc-parse/latest/aoc_parse/struct.ParseError.html)
- [`std::str::FromStr`](https://doc.rust-lang.org/std/str/trait.FromStr.html)
- `aoc_parse::parser`
- `macros::{part, Sample}`

### Minimum working code

```rust
struct Input {
    numbers: Vec<u32>,
}

impl FromStr for Input {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        parser!(numbers:line(repeat_sep(u32, " ")) => Self { numbers }).parse(text)
    }
}

macros::aoc!();

#[part]
fn part_one(
    input: Input,
    [
        Sample { input: "1 2", expected: "1" },
        Sample { input: "2 3", expected: "2" },
    ]: [Sample],
) {
    input.numbers[0]
}

#[part]
fn part_two(input: Input) {
    input.numbers.len()
}
```
