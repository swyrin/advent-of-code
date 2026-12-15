use counter::Counter;

struct Input {
    pub(crate) pairs: Vec<(u64, u64)>,
}

impl FromStr for Input {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        parse!(text, pairs:lines(u64 "   " u64) => Self { pairs })
    }
}

macros::aoc!();

#[part]
fn part_one(
    input: Input,
    [
        Sample {
            input: "3   4
4   3
2   5
1   3
3   9
3   3",
            expected: "11",
        },
    ]: _,
) {
    let (mut left, mut right): (Vec<u64>, Vec<u64>) = input.pairs.iter().copied().unzip();
    left.sort_unstable();
    right.sort_unstable();

    left.into_iter().zip(right).map(|(left, right)| left.abs_diff(right)).sum::<u64>()
}

#[part]
fn part_two(
    input: Input,
    [
        Sample {
            input: "3   4
4   3
2   5
1   3
3   9
3   3",
            expected: "31",
        },
    ]: _,
) {
    let (left_values, right_values): (Vec<u64>, Vec<u64>) = input.pairs.iter().copied().unzip();
    let right_counts = right_values.iter().copied().collect::<Counter<u64, u64>>();

    left_values
        .iter()
        .map(|&value| u128::from(value) * u128::from(right_counts[&value]))
        .sum::<u128>()
}
