struct Input {
    rows: Vec<String>,
}

impl FromStr for Input {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        parser!(rows:lines(string(any_char+)) => Self { rows }).parse(text)
    }
}

macros::aoc!();

#[part]
fn part_one(input: Input, []: [Sample]) {
    input.rows.len()
}
