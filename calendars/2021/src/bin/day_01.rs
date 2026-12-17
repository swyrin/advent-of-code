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
            input: "199
200
208
210
200
207
240
269
260
263",
            expected: "7",
        },
    ]: [Sample],
) {
    let mut increases = 0;

    let mut previous = *input.numbers.first().unwrap();

    for number in input.numbers.iter().skip(1) {
        if (*number) > previous {
            increases += 1;
        }

        previous = *number;
    }

    increases
}

#[part]
fn part_two(
    input: Input,
    [
        Sample {
            input: "199
200
208
210
200
207
240
269
260
263",
            expected: "5",
        },
    ]: [Sample],
) {
    let mut increases = 0;

    let mut number1 = *input.numbers.first().unwrap();
    let mut number2 = *input.numbers.get(1).unwrap();
    let mut number3 = *input.numbers.get(2).unwrap();
    let mut sum = number1 + number2 + number3;

    for number in input.numbers.iter().skip(3) {
        number1 = number2;
        number2 = number3;
        number3 = *number;

        if number1 + number2 + number3 > sum {
            increases += 1;
        }

        sum = number1 + number2 + number3;
    }

    increases
}
