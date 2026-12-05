use std::collections::HashSet;

use aoc_prelude::itertools::{self, Itertools};
use macros::{AocInput, aoc, part, sample};

aoc!();

#[derive(Debug)]
pub(crate) enum Operation {
    Append(u32),
    MultiplyBy(u32),
    DivideBy(u32),
    ChangeAllDigitTo(u32, u32),
    ToOctal,
    Backspace,
}

#[derive(AocInput)]
struct Input {
    #[parse(
        rule op: Operation = {
            "[" val:u32 "]" => Operation::Append(val),
            "[*" val:u32 "]" => Operation::MultiplyBy(val),
            "[/" val:u32 "]" => Operation::DivideBy(val),
            "[" from:u32 "->" to:u32 "]" => Operation::ChangeAllDigitTo(from, to),
            "[" "oct" "]" => Operation::ToOctal,
            "[" "bksp" "]" => Operation::Backspace,
        };

        repeat_sep(op, ' ')
    )]
    pub(crate) operations: Vec<Operation>,
}

#[part]
#[sample(input = "[9] [*9] [/2] [1->9] [oct] [bksp]", expected = "4268")]
fn part_one(
    Input {
        operations,
    }: &Input,
) -> impl std::fmt::Display {
    let button_presses = 3;
    let mut the_finals: HashSet<u32> = HashSet::new();

    let combinations: Vec<Vec<&Operation>> = (button_presses..=button_presses)
        .flat_map(|v| itertools::repeat_n(operations.iter(), v).multi_cartesian_product())
        .collect();

    for combo in combinations {
        let mut screen_value = String::from("0");

        for operation in combo {
            match operation {
                Operation::Append(x) => {
                    screen_value.push_str(format!("{x}").as_str());
                },
                Operation::Backspace => {
                    let x = screen_value.pop();

                    if x.is_none() {
                        screen_value = String::from("0")
                    }
                },
                Operation::MultiplyBy(x) => {
                    if screen_value.is_empty() {
                        screen_value = String::from("0");
                    }

                    let number = screen_value.parse::<u32>().unwrap();
                    let postvalue = number * x;

                    screen_value = format!("{postvalue}");
                },
                Operation::DivideBy(x) => {
                    if screen_value.is_empty() {
                        screen_value = String::from("0");
                    }

                    let number = screen_value.parse::<u32>().unwrap();
                    let postvalue = number / x;

                    screen_value = format!("{postvalue}");
                },
                Operation::ChangeAllDigitTo(from, to) => {
                    let from_shadow = format!("{from}");
                    let to_shadow = format!("{to}");

                    screen_value = screen_value.replace(&from_shadow, &to_shadow);
                },
                Operation::ToOctal => {
                    if screen_value.is_empty() {
                        screen_value = String::from("0");
                    }

                    let number = screen_value.parse::<u32>().unwrap();
                    let oct = format!("{:o}", number);

                    screen_value = oct;
                },
            }
        }

        if !screen_value.is_empty() {
            let contestant = screen_value.parse::<u32>().unwrap();

            if contestant == 0 {
                continue;
            }

            the_finals.insert(contestant);
        }
    }

    the_finals.iter().sum::<u32>()
}
