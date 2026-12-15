use macros::{AocInput, aoc, part};

#[derive(AocInput)]
struct Input {
    #[allow(unused)]
    #[parse(line(u32))]
    pub(crate) number: u32,
}

#[derive(AocInput)]
struct Input2 {
    #[allow(unused)]
    #[parse(line(u32))]
    pub(crate) number: u32,
}

aoc!();

#[part]
fn part_one(
    Input {
        ..
    }: Input,
    [
        Sample {
            input: "69",
            expected: "69",
        },
    ]: [Sample],
) {
    69
}

#[part]
fn part_two(
    Input2 {
        ..
    }: Input2,
    [
        Sample {
            input: "420",
            expected: "420",
        },
    ]: [Sample],
) {
    420
}
