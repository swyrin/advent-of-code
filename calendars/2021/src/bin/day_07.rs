struct Input {
    pub(crate) numbers: Vec<u32>,
}

impl FromStr for Input {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        parser!(numbers:line(repeat_sep(u32, ",")) => Self { numbers }).parse(text)
    }
}

macros::aoc!();

#[part]
fn part_one(
    input: Input,
    [
        Sample {
            input: "16,1,2,0,4,2,7,1,2,14",
            expected: "37",
        },
    ]: [Sample],
) {
    let mut sorted = input.numbers.clone();
    sorted.sort();

    let middle = sorted.len() / 2;

    // https://en.wikipedia.org/wiki/Geometric_median#Properties
    let median = if sorted.len() % 2 == 0 {
        (sorted[middle] + sorted[middle - 1]) / 2
    } else {
        sorted[middle]
    };

    input.numbers.iter().map(|x| x.abs_diff(median)).sum::<u32>()
}

// #[part]
// fn part_two(
//     Input { .. }: Input,
//     [
//         Sample {
//             input: "16,1,2,0,4,2,7,1,2,14",
//             expected: "168",
//         },
//     ]: [Sample],
// ) {
//     420
// }
