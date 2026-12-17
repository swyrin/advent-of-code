use std::collections::{HashMap, HashSet};

struct Input {
    content: String,
}

impl FromStr for Input {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        parser!(content:string(any_char*) => Self { content }).parse(text)
    }
}

macros::aoc!();

#[part]
fn part_one(
    input: Input,
    [
        Sample {
            input:
                ".......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............",
            expected: "21",
        },
    ]: [Sample],
) {
    let mut required_columns = HashSet::new();
    let lines = input.content.lines();

    for line in lines.clone().take(1) {
        for (column, character) in line.chars().enumerate() {
            if character == 'S' {
                required_columns.insert(column);
                break;
            }
        }
    }

    let mut total = 0_u128;

    for line in lines.skip(2).step_by(2) {
        let mut processed_columns = HashSet::new();
        let mut next_required_columns = HashSet::new();

        for (column, character) in line.chars().enumerate() {
            if character == '^' && required_columns.contains(&column) {
                processed_columns.insert(column);
                total += 1;
                next_required_columns.insert(column - 1);
                next_required_columns.insert(column + 1);
            }
        }

        for column in processed_columns {
            required_columns.remove(&column);
        }

        required_columns.extend(next_required_columns);
    }

    total
}

#[part]
fn part_two(
    input: Input,
    [
        Sample {
            input:
                ".......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............",
            expected: "40",
        },
    ]: [Sample],
) {
    // how many rays reach x
    let mut rays: HashMap<usize, u128> = HashMap::new();
    let lines = input.content.lines();

    for line in lines.clone().take(1) {
        for (column, character) in line.chars().enumerate() {
            if character == 'S' {
                rays.insert(column, 1);
                break;
            }
        }
    }

    for line in lines.skip(2).step_by(2) {
        let mut next_rays = HashMap::new();

        for (column, character) in line.chars().enumerate() {
            if let Some(ray_count) = rays.get(&column) {
                if character == '^' {
                    *next_rays.entry(column + 1).or_insert(0) += ray_count;
                    *next_rays.entry(column - 1).or_insert(0) += ray_count;
                } else {
                    *next_rays.entry(column).or_insert(0) += ray_count;
                }
            }
        }

        rays = next_rays;
    }

    rays.values().copied().sum::<u128>()
}
