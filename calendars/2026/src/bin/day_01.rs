use itertools::Itertools;

struct Input {
    pub(crate) numbers: Vec<u32>,
}

impl FromStr for Input {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        parser!(numbers:lines(u32) => Self { numbers }).parse(text)
    }
}

macros::aoc!();

#[part]
fn part_one(
    input: Input,
    [
        Sample {
            input: r"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76",
            expected: "186276",
        },
    ]: [Sample],
) {
    let numbers = input.numbers;

    let cnt = numbers.iter().collect::<counter::Counter<_>>();

    let cnt: Vec<(&&u32, &usize)> = cnt.iter().sorted_by(|a, b| Ord::cmp(b.1, a.1)).collect();

    let cnt: Vec<u32> = cnt.iter().take(3).map(|(value, _)| ***value).collect();

    cnt.iter().product::<u32>()
}

#[part]
fn part_two(
    input: Input,
    [
        Sample {
            input: r"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76",
            expected: "193050",
        },
    ]: [Sample],
) {
    let numbers = input.numbers;

    let cnt = numbers.iter().collect::<counter::Counter<_>>();

    let cnt: Vec<(&&u32, &usize)> = cnt.iter().sorted_by(|a, b| Ord::cmp(a.1, b.1)).collect();

    let cnt: Vec<u32> = cnt.iter().take(3).map(|(value, _)| ***value).collect();

    cnt.iter().product::<u32>()
}
