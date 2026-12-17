use macros::aoc_parse::{Parser, parser};
use range_set_blaze::RangeSetBlaze;

#[derive(Clone, Copy)]
enum Condition {
    LessThan(i64),
    MoreThan(i64),
}

impl Condition {
    fn holds_for(self, x: i64) -> bool {
        match self {
            Condition::LessThan(c) => x < c,
            Condition::MoreThan(c) => x > c,
        }
    }

    fn as_range(self) -> RangeSetBlaze<i64> {
        match self {
            Condition::LessThan(c) => RangeSetBlaze::from_iter([i64::MIN..=c - 1]),
            Condition::MoreThan(c) => RangeSetBlaze::from_iter([c + 1..=i64::MAX]),
        }
    }
}

#[derive(Clone, Copy)]
enum Operation {
    AddWith(i64),
    AddWithCondition(i64, Condition),
    ReduceBy(i64),
    ReduceByCondition(i64, Condition),
}

struct Input {
    operations: Vec<Operation>,
}

impl FromStr for Input {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let op = parser!(
            {
                "acc = acc + " val:i64 => Operation::AddWith(val),
                "acc = " val:i64 " - acc" => Operation::ReduceBy(val),
                "acc = acc + " val:i64 " if acc > " cond:i64 => Operation::AddWithCondition(val, Condition::MoreThan(cond)),
                "acc = acc + " val:i64 " if acc < " cond:i64 => Operation::AddWithCondition(val, Condition::LessThan(cond)),
                "acc = " val:i64 " - acc if acc > " cond:i64 => Operation::ReduceByCondition(val, Condition::MoreThan(cond)),
                "acc = " val:i64 " - acc if acc < " cond:i64 => Operation::ReduceByCondition(val, Condition::LessThan(cond))
            }
        );

        let operations = parser!(lines(op));
        let operations = operations.parse(text)?;

        Ok(Self {
            operations,
        })
    }
}

macros::aoc!();

#[part]
fn part_one(
    input: Input,
    [
        Sample {
            input:
                "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359",
            expected: "3545",
        },
    ]: [Sample],
) {
    let mut value = 2026;

    for op in input.operations {
        match op {
            Operation::AddWith(v) => value += v,
            Operation::ReduceBy(v) => value = v - value,
            Operation::AddWithCondition(v, condition) => {
                if condition.holds_for(value) {
                    value += v;
                }
            },
            Operation::ReduceByCondition(v, condition) => {
                if condition.holds_for(value) {
                    value = v - value;
                }
            },
        }
    }

    value
}

#[part]
fn part_two(
    input: Input,
    [
        Sample {
            input:
                "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359",
            expected: "40",
        },
    ]: [Sample],
) {
    // idea: https://www.reddit.com/r/adventofcode/s/jqKcvCv5i5

    // tl;dw: range merging.

    let mut decisions: RangeSetBlaze<i64> = RangeSetBlaze::from_iter(2026..=2026);

    for operation in input.operations.iter().rev() {
        decisions = match operation {
            // new = old + v
            // old = new - v
            Operation::AddWith(v) => decisions
                .ranges()
                .map(|range| {
                    let (s, e) = (range.start(), range.end());

                    (s - v)..=(e - v)
                })
                .collect(),

            // new = v - old
            // old = v - new
            Operation::ReduceBy(v) => {
                decisions
                    .ranges()
                    .map(|range| {
                        let (s, e) = (range.start(), range.end());

                        // TODO: why the fuck is this empty?
                        // (v - s)..=(v - e)
                        (v - e)..=(v - s)
                    })
                    .collect()
            },

            Operation::AddWithCondition(v, cond) => {
                let condition_coverage = cond.as_range();

                // condition: >x
                //                                > x
                // decisions           |===========|=======|
                //                                 |
                // the_same            |===========|
                //                                 |
                // shifted         |===============|===|
                //                                 |
                // got_changed                     |===|
                //                                 |
                // new                 |===========|===|

                // condition: < x
                //
                //                                < x
                // decisions               |=======|===========|
                //                                 |
                // the_same                        |===========|
                //                                 |
                // shifted             |===========|=======|
                //                                 |
                // got_changed         |===========|
                //                                 |
                // new                 |===========|===========|

                let the_same = &decisions - &condition_coverage;

                let shifted: RangeSetBlaze<i64> = decisions
                    .ranges()
                    .map(|range| {
                        let (s, e) = (range.start(), range.end());

                        (s - v)..=(e - v)
                    })
                    .collect();

                let got_changed = shifted & condition_coverage;

                the_same | got_changed
            },

            Operation::ReduceByCondition(v, cond) => {
                let condition_coverage = cond.as_range();
                let the_same: RangeSetBlaze<i64> = &decisions - &condition_coverage;

                let shifted: RangeSetBlaze<i64> = decisions
                    .ranges()
                    .map(|range| {
                        let (s, e) = (range.start(), range.end());

                        // TODO: why the fuck is this empty?
                        // (v - s)..=(v - e)
                        (v - e)..=(v - s)
                    })
                    .collect();

                let got_changed = shifted & condition_coverage;

                the_same | got_changed
            },
        }
    }

    decisions.len()
}
