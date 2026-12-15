use aoc_prelude::counter::Counter;
use macros::{AocInput, aoc, part};

#[derive(AocInput)]
struct Input {
    #[parse(lines(u64 "   " u64))]
    pub(crate) pairs: Vec<(u64, u64)>,
}
aoc!();

#[part]
fn part_one(
    Input {
        pairs,
    }: Input,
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
    ]: [Sample],
) {
    let (mut left, mut right): (Vec<u64>, Vec<u64>) = pairs.iter().copied().unzip();
    left.sort_unstable();
    right.sort_unstable();

    left.into_iter().zip(right).map(|(left, right)| left.abs_diff(right)).sum::<u64>()
}

#[part]
fn part_two(
    Input {
        pairs,
    }: Input,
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
    ]: [Sample],
) {
    let (left_values, right_values): (Vec<u64>, Vec<u64>) = pairs.iter().copied().unzip();
    let right_counts = right_values.iter().copied().collect::<Counter<u64, u64>>();

    left_values
        .iter()
        .map(|&value| u128::from(value) * u128::from(right_counts[&value]))
        .sum::<u128>()
}
