use std::collections::{HashSet, VecDeque};

use itertools::{self, Itertools};

macros::aoc!();

#[derive(Debug)]
pub(crate) enum Operation {
    Append(u32),
    MultiplyBy(u32),
    DivideBy(u32),
    ChangeAllDigitTo(u32, u32),
    ToOctal,
    Backspace,
}

struct Input {
    pub(crate) operations: Vec<Operation>,
}

impl FromStr for Input {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        parser!(
            rule op: Operation = {
                "[" val:u32 "]" => Operation::Append(val),
                "[*" val:u32 "]" => Operation::MultiplyBy(val),
                "[/" val:u32 "]" => Operation::DivideBy(val),
                "[" from:u32 "->" to:u32 "]" => Operation::ChangeAllDigitTo(from, to),
                "[" "oct" "]" => Operation::ToOctal,
                "[" "bksp" "]" => Operation::Backspace,
            };

            operations:repeat_sep(op, ' ')
                => Self { operations }
        )
        .parse(text)
    }
}

#[part]
fn part_one(
    input: Input,
    [
        Sample {
            input: "[9] [*9] [/2] [1->9] [oct] [bksp]",
            expected: "4268",
        },
    ]: [Sample],
) {
    let button_presses = 3;
    let mut the_finals: HashSet<u32> = HashSet::new();

    let combinations: Vec<Vec<&Operation>> = (button_presses..=button_presses)
        .flat_map(|v| itertools::repeat_n(input.operations.iter(), v).multi_cartesian_product())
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

#[part]
fn part_two(
    input: Input,
    [
        Sample {
            input: "[9] [*9] [/2] [1->9] [oct] [bksp]",
            expected: "35332647",
        },
    ]: [Sample],
) {
    let mut reachable_screens: HashSet<String> = HashSet::from([String::from("0")]);
    let mut queue: VecDeque<String> = VecDeque::from([String::from("0")]);

    // TL;DR BFS.
    //
    // I really think Eric loves BFS as a whole?
    while let Some(screen_value) = queue.pop_front() {
        for operation in input.operations.iter() {
            let mut changed = screen_value.clone();

            match operation {
                Operation::Append(x) => {
                    changed.push_str(format!("{x}").as_str());
                },
                Operation::Backspace => {
                    let x = changed.pop();

                    if x.is_none() {
                        changed = String::from("0")
                    }
                },
                Operation::MultiplyBy(x) => {
                    if changed.is_empty() {
                        changed = String::from("0");
                    }

                    let number = changed.parse::<u32>().unwrap();
                    let postvalue = number * x;

                    changed = format!("{postvalue}");
                },
                Operation::DivideBy(x) => {
                    if changed.is_empty() {
                        changed = String::from("0");
                    }

                    let number = changed.parse::<u32>().unwrap();
                    let postvalue = number / x;

                    changed = format!("{postvalue}");
                },
                Operation::ChangeAllDigitTo(from, to) => {
                    let from_shadow = format!("{from}");
                    let to_shadow = format!("{to}");

                    changed = changed.replace(&from_shadow, &to_shadow);
                },
                Operation::ToOctal => {
                    if changed.is_empty() {
                        changed = String::from("0");
                    }

                    let number = changed.parse::<u32>().unwrap();
                    let oct = format!("{:o}", number);

                    changed = oct;
                },
            }

            // "In this case, the fancy microwave's screen can only display at most four digits"
            if changed.len() <= 4 && reachable_screens.insert(changed.clone()) {
                queue.push_back(changed);
            }
        }
    }

    let mut the_finals: HashSet<u32> = HashSet::new();

    for screen_value in reachable_screens {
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
