use swiss_knife::matrix_traversal::neighbors::adjacent_neighbors;

struct Input {
    pub(crate) grid: Vec<Vec<usize>>,
}

impl FromStr for Input {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        parse!(text, grid:lines(digit+) => Self { grid })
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
    ]: _,
) {
    let nrows = input.grid.len();
    let ncols = input.grid[0].len();

    let mut total = 0;

    for row in 0..nrows {
        'outer: for col in 0..ncols {
            let height = input.grid[row][col];

            let deltas = adjacent_neighbors(&input.grid, (row, col));

            for (new_row, new_col) in deltas.iter().step_by(2) {
                if let Some(r) = input.grid.get(*new_row)
                    && let Some(&v) = r.get(*new_col)
                    && height >= v
                {
                    continue 'outer;
                }
            }

            total += height + 1;
        }
    }

    total
}
