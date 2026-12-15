use aoc_prelude::range_set_blaze::RangeSetBlaze;
use macros::{AocInput, aoc, part};

#[derive(AocInput)]
struct Input {
    #[parse(rs:section(lines(a:i64 "-" b:i64 => a..=b)) => RangeSetBlaze::from_iter(rs))]
    pub(crate) ranges: RangeSetBlaze<i64>,
    #[parse(section(lines(i64)))]
    pub(crate) numbers: Vec<i64>,
}
aoc!();

#[part]
fn part_one(
    Input {
        ranges,
        numbers,
    }: Input,
    [
        Sample {
            input: "3-5
10-14
16-20
12-18

1
5
8
11
17
32",
            expected: "3",
        },
    ]: [Sample],
) {
    numbers.iter().filter(|&number| ranges.contains(*number)).count()
}

#[part]
fn part_two(
    Input {
        ranges, ..
    }: Input,
    [
        Sample {
            input: "3-5
10-14
16-20
12-18

1
5
8
11
17
32",
            expected: "14",
        },
    ]: [Sample],
) {
    ranges.len()
}
