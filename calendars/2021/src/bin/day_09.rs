use pathfinding::matrix::Matrix;

struct Input {
    pub(crate) grid: Vec<Vec<usize>>,
}

impl FromStr for Input {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        parser!(grid:lines(digit+) => Self { grid }).parse(text)
    }
}

macros::aoc!();

#[part]
fn part_one(
    input: Input,
    [
        Sample {
            input: "2199943210
3987894921
9856789892
8767896789
9899965678",
            expected: "15",
        },
    ]: [Sample],
) {
    let grid = Matrix::from_rows(input.grid).expect("rows of equal length");

    grid.keys()
        .filter(|&position| {
            grid.neighbours(position, false).all(|next| grid[position] < grid[next])
        })
        .map(|position| grid[position] + 1)
        .sum::<usize>()
}
