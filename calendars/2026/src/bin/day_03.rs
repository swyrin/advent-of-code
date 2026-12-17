use std::collections::HashSet;

#[derive(PartialEq, Eq)]
pub(crate) enum GridCell {
    Fence,
    Grass,
}

struct Input {
    pub(crate) grid: Vec<Vec<GridCell>>,
}

impl FromStr for Input {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        parser!(
            rule cell: GridCell = {
                "#" => GridCell::Fence,
                "." => GridCell::Grass
            };

            grid:lines(cell+)
                => Self { grid }
        )
        .parse(text)
    }
}

pub(crate) struct Point {
    pub(crate) x: i32,
    pub(crate) y: i32,
}

impl Point {
    fn is_fence(&self, fences: &HashSet<(i32, i32)>) -> bool {
        fences.contains(&(self.y, self.x))
    }
}

macros::aoc!();

#[part]
fn part_one(
    input: Input,
    [
        Sample {
            input: r"#...#
.....
.....
.....
#...#",
            expected: "1",
        },
        Sample {
            input: r".#..#
.....
.....
.#..#
.....",
            expected: "1",
        },
        Sample {
            input: r".....
.....
.##..
.##..
.....",
            expected: "1",
        },
        Sample {
            input: r"#.###
.##.#
##.##
.#.#.
.##.#",
            expected: "1",
        },
        Sample {
            input: r"#..#
.##.
.##.
#..#",
            expected: "2",
        },
        Sample {
            input: r"#...#
.....
..#.#
.....
#.#.#",
            expected: "2",
        },
        Sample {
            input: r"#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
            expected: "2",
        },
        Sample {
            input: r".##..
.##.#
.....
#.##.
..##.",
            expected: "2",
        },
        Sample {
            input: r"#.#.#
.....
#.#.#
.....
#.#.#",
            expected: "5",
        },
        Sample {
            input: r"#####
#####
#####
#####
#####",
            expected: "30",
        },
    ]: [Sample],
) {
    let mut fences: HashSet<(i32, i32)> = HashSet::new();

    for (r, row) in input.grid.iter().enumerate() {
        for (c, value) in row.iter().enumerate() {
            if *value == GridCell::Fence {
                fences.insert((r as i32, c as i32));
            }
        }
    }

    let mut count = 0;

    for (r, c) in fences.clone() {
        let inner_clone = fences.clone();

        let not_self: Vec<(i32, i32)> =
            inner_clone.iter().filter(|&&p| p != (r, c)).copied().collect();

        for (ir, ic) in not_self {
            let diff_y = ir - r;
            let diff_x = ic - c;

            // I think Eric will have a brilliant idea for
            // including a slanted/rotated square...
            if diff_x != 0 && diff_y != 0 {
                continue;
            }

            let top_left = Point {
                x: c,
                y: r,
            };

            let bot_left = Point {
                x: top_left.x - diff_y,
                y: top_left.y + diff_x,
            };

            let top_right = Point {
                x: top_left.x + diff_x,
                y: top_left.y + diff_y,
            };

            let bot_right = Point {
                x: top_right.x - diff_y,
                y: top_right.y + diff_x,
            };

            if top_left.is_fence(&fences)
                && top_right.is_fence(&fences)
                && bot_right.is_fence(&fences)
                && bot_left.is_fence(&fences)
            {
                count += 1;
            }
        }
    }

    // we count each corners like(?) 4 times
    // too lazy to do a "visited check"
    count / 4
}

#[part]
fn part_two(
    input: Input,
    [
        Sample {
            input: r"#...#
.....
.....
.....
#...#",
            expected: "1",
        },
        Sample {
            input: r".#...
....#
.....
#....
...#.",
            expected: "1",
        },
        Sample {
            input: r"..#..
.....
#...#
.....
..#..",
            expected: "1",
        },
        Sample {
            input: r"....#..
.......
#......
.......
......#
.......
..#....",
            expected: "1",
        },
        Sample {
            input: r"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
            expected: "6",
        },
        Sample {
            input: r"..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
            expected: "6",
        },
        Sample {
            input: r"#.###
.##.#
##.##
.#.#.
.##.#",
            expected: "5",
        },
        Sample {
            input: r"#######
#######
#######
#######
#######
#######
#######",
            expected: "196",
        },
    ]: [Sample],
) {
    let mut fences: HashSet<(i32, i32)> = HashSet::new();

    for (r, row) in input.grid.iter().enumerate() {
        for (c, value) in row.iter().enumerate() {
            if *value == GridCell::Fence {
                fences.insert((r as i32, c as i32));
            }
        }
    }

    let mut count = 0;

    for (r, c) in fences.clone() {
        let inner_clone = fences.clone();

        let not_self: Vec<(i32, i32)> =
            inner_clone.iter().filter(|&&p| p != (r, c)).copied().collect();

        for (ir, ic) in not_self {
            let diff_y = ir - r;
            let diff_x = ic - c;

            // knew it.
            //
            // if diff_x != 0 && diff_y != 0 {
            //     continue;
            // }

            let top_left = Point {
                x: c,
                y: r,
            };

            let bot_left = Point {
                x: top_left.x - diff_y,
                y: top_left.y + diff_x,
            };

            let top_right = Point {
                x: top_left.x + diff_x,
                y: top_left.y + diff_y,
            };

            let bot_right = Point {
                x: top_right.x - diff_y,
                y: top_right.y + diff_x,
            };

            if top_left.is_fence(&fences)
                && top_right.is_fence(&fences)
                && bot_right.is_fence(&fences)
                && bot_left.is_fence(&fences)
            {
                count += 1;
            }
        }
    }

    // we count each corners like(?) 4 times
    // too lazy to do a "visited check"
    count / 4
}
