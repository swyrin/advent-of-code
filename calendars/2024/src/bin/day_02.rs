type Report = Vec<u32>;

struct Input {
    pub(crate) reports: Vec<Report>,
}

impl FromStr for Input {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        parser!(reports:lines(repeat_sep(u32, " ")) => Self { reports }).parse(text)
    }
}

fn is_safe(report: &[u32]) -> bool {
    let increasing = report
        .windows(2)
        .all(|pair| pair[0] < pair[1] && (1..=3).contains(&pair[0].abs_diff(pair[1])));
    let decreasing = report
        .windows(2)
        .all(|pair| pair[0] > pair[1] && (1..=3).contains(&pair[0].abs_diff(pair[1])));

    increasing || decreasing
}

macros::aoc!();

#[part]
fn part_one(
    input: Input,
    [
        Sample {
            input: "7 6 4 2 1
1 2 7 8 9
9 7 6 2 1
1 3 2 4 5
8 6 4 4 1
1 3 6 7 9",
            expected: "2",
        },
    ]: [Sample],
) {
    input.reports.iter().filter(|report| is_safe(report)).count()
}

#[part]
fn part_two(
    input: Input,
    [
        Sample {
            input: "7 6 4 2 1
1 2 7 8 9
9 7 6 2 1
1 3 2 4 5
8 6 4 4 1
1 3 6 7 9",
            expected: "4",
        },
    ]: [Sample],
) {
    input
        .reports
        .iter()
        .filter(|report| {
            is_safe(report)
                || (0..report.len()).any(|removed| {
                    let candidate = report
                        .iter()
                        .enumerate()
                        .filter_map(|(index, value)| (index != removed).then_some(*value))
                        .collect::<Vec<_>>();
                    is_safe(&candidate)
                })
        })
        .count()
}
