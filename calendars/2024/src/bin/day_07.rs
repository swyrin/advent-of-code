use std::collections::HashSet;

struct Input {
    pub(crate) equations: Vec<(u64, Vec<u64>)>,
}

impl FromStr for Input {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        parser!(equations:lines(u64 ": " repeat_sep(u64, " ")) => Self { equations }).parse(text)
    }
}

fn concatenate(left: u64, right: u64) -> Option<u64> {
    let mut factor = 10_u64;
    let mut remaining = right;
    while remaining >= 10 {
        factor = factor.checked_mul(10)?;
        remaining /= 10;
    }
    left.checked_mul(factor)?.checked_add(right)
}

fn can_solve(target: u64, values: &[u64], allow_concatenation: bool) -> bool {
    fn search(
        target: u64,
        values: &[u64],
        index: usize,
        current: u64,
        allow_concatenation: bool,
        failed: &mut HashSet<(usize, u64)>,
    ) -> bool {
        if index == values.len() {
            return current == target;
        }
        if failed.contains(&(index, current)) {
            return false;
        }

        let next = values[index];
        let solved = current.checked_add(next).is_some_and(|value| {
            search(target, values, index + 1, value, allow_concatenation, failed)
        }) || current.checked_mul(next).is_some_and(|value| {
            search(target, values, index + 1, value, allow_concatenation, failed)
        }) || (allow_concatenation
            && concatenate(current, next).is_some_and(|value| {
                search(target, values, index + 1, value, allow_concatenation, failed)
            }));

        if !solved {
            failed.insert((index, current));
        }
        solved
    }

    let Some((&first, _)) = values.split_first() else {
        return false;
    };
    search(target, values, 1, first, allow_concatenation, &mut HashSet::new())
}

fn calibration_result(input: &Input, allow_concatenation: bool) -> u128 {
    input
        .equations
        .iter()
        .filter(|(target, values)| can_solve(*target, values, allow_concatenation))
        .map(|(target, _)| u128::from(*target))
        .sum()
}

macros::aoc!();

#[part]
fn part_one(
    input: Input,
    [
        Sample {
            input:
                "190: 10 19
3267: 81 40 27
83: 17 5
156: 15 6
7290: 6 8 6 15
161011: 16 10 13
192: 17 8 14
21037: 9 7 18 13
292: 11 6 16 20",
            expected: "3749",
        },
    ]: [Sample],
) {
    calibration_result(&input, false)
}

#[part]
fn part_two(
    input: Input,
    [
        Sample {
            input:
                "190: 10 19
3267: 81 40 27
83: 17 5
156: 15 6
7290: 6 8 6 15
161011: 16 10 13
192: 17 8 14
21037: 9 7 18 13
292: 11 6 16 20",
            expected: "11387",
        },
    ]: [Sample],
) {
    calibration_result(&input, true)
}
