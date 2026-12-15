use aoc_prelude::swiss_knife::matrix_traversal::neighbors::adjacent_neighbors;
use macros::{AocInput, aoc, part};

#[derive(AocInput)]
struct Input {
    #[parse(lines(digit+))]
    pub(crate) grid: Vec<Vec<usize>>,
}

aoc!();

#[part]
fn part_one(
    Input {
        grid,
    }: Input,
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
    let nrows = grid.len();
    let ncols = grid[0].len();

    let mut total = 0;

    for row in 0..nrows {
        'outer: for col in 0..ncols {
            let height = grid[row][col];

            let deltas = adjacent_neighbors(&grid, (row, col));

            for (new_row, new_col) in deltas.iter().step_by(2) {
                if let Some(r) = grid.get(*new_row)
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
