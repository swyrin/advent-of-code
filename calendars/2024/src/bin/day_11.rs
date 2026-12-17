use std::collections::HashMap;

struct Input {
    stones: Vec<u128>,
}

impl FromStr for Input {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        parser!(stones:line(repeat_sep(u128, " ")) => Self { stones }).parse(text)
    }
}

fn digit_count(value: u128) -> u32 {
    if value == 0 { 1 } else { value.ilog10() + 1 }
}

fn blink(input: &Input, times: usize) -> u128 {
    let mut stones = HashMap::<u128, u128>::new();
    for &stone in &input.stones {
        *stones.entry(stone).or_default() += 1;
    }

    for _ in 0..times {
        let mut next = HashMap::<u128, u128>::new();

        for (stone, count) in stones {
            if stone == 0 {
                *next.entry(1).or_default() += count;
            } else {
                let digits = digit_count(stone);
                if digits.is_multiple_of(2) {
                    let divisor = 10_u128.pow(digits / 2);
                    *next.entry(stone / divisor).or_default() += count;
                    *next.entry(stone % divisor).or_default() += count;
                } else {
                    *next.entry(stone * 2024).or_default() += count;
                }
            }
        }

        stones = next;
    }

    stones.values().sum()
}

macros::aoc!();

#[part]
fn part_one(
    input: Input,
    [
        Sample {
            input: "125 17",
            expected: "55312",
        },
    ]: [Sample],
) {
    blink(&input, 25)
}

#[part]
fn part_two(
    input: Input,
    [
        Sample {
            input: "125 17",
            expected: "65601038650482",
        },
    ]: [Sample],
) {
    blink(&input, 75)
}
