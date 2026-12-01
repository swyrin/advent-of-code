use aoc_prelude::counter;
use aoc_prelude::itertools::Itertools;
use macros::{AocInput, aoc, part, sample};

#[derive(AocInput)]
struct Input {
    #[parse(lines(u32))]
    pub(crate) numbers: Vec<u32>,
}

aoc!();

#[part]
#[sample(
    input = r"57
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
    expected = "186276"
)]
fn part_one(
    Input {
        numbers,
    }: &Input,
) -> impl std::fmt::Display {
    let numbers = numbers.clone();

    let cnt = numbers.iter().collect::<counter::Counter<_>>();

    let cnt: Vec<(&&u32, &usize)> = cnt.iter().sorted_by(|a, b| Ord::cmp(b.1, a.1)).collect();

    let cnt: Vec<u32> = cnt.iter().take(3).map(|(value, _)| ***value).collect();

    cnt.iter().product::<u32>()
}

#[part]
#[sample(
    input = r"57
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
    expected = "193050"
)]
fn part_two(
    Input {
        numbers,
    }: &Input,
) -> impl std::fmt::Display {
    let numbers = numbers.clone();

    let cnt = numbers.iter().collect::<counter::Counter<_>>();

    let cnt: Vec<(&&u32, &usize)> = cnt.iter().sorted_by(|a, b| Ord::cmp(a.1, b.1)).collect();

    let cnt: Vec<u32> = cnt.iter().take(3).map(|(value, _)| ***value).collect();

    cnt.iter().product::<u32>()
}
