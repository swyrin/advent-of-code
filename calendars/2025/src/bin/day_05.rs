use range_set_blaze::RangeSetBlaze;

struct Input {
    pub(crate) ranges: RangeSetBlaze<i64>,
    pub(crate) numbers: Vec<i64>,
}

impl FromStr for Input {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        parser!(
            rs:section(lines(a:i64 "-" b:i64 => a..=b))
            numbers:section(lines(i64))
                => Self { ranges: RangeSetBlaze::from_iter(rs), numbers }
        )
        .parse(text)
    }
}

macros::aoc!();

#[part]
fn part_one(
    input: Input,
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
    input.numbers.iter().filter(|&number| input.ranges.contains(*number)).count()
}

#[part]
fn part_two(
    input: Input,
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
    input.ranges.len()
}
