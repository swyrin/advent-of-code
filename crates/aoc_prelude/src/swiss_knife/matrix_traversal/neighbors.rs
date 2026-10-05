/// Return all valid adjacents of a position on a grid, clock-wise from 1200.
///
/// # Parameters
///
/// - `grid` is the reference grid to look onto.
/// - `starting` is the `(y, x)` / `(row, col)` coordinate to get neighbors.
///
/// # Notes
///
/// You may want to use [`.iter().step_by(2)`] to get only direct ones.
pub fn adjacent_neighbors<T>(grid: &[Vec<T>], starting: (usize, usize)) -> Vec<(usize, usize)> {
    let (r, c) = starting;

    let output = [
        (r.checked_sub(1), Some(c)),          // upper
        (r.checked_sub(1), c.checked_add(1)), // upper-right
        (Some(r), c.checked_add(1)),          // right
        (r.checked_add(1), c.checked_add(1)), // lower-right
        (r.checked_add(1), Some(c)),          // lower
        (r.checked_add(1), c.checked_sub(1)), // lower-left
        (Some(r), c.checked_sub(1)),          // left
        (r.checked_sub(1), c.checked_sub(1)), // upper-left
    ];

    let nrow = grid.len();
    let ncol = grid[0].len();

    output
        .iter()
        .filter(|(r, c)| r.is_some() && c.is_some())
        .map(|(a, b)| {
            // I would be disappointed at Rust
            // if this shit even panics.
            let a = a.unwrap();
            let b = b.unwrap();

            (a, b)
        })
        .filter(|(r, c)| {
            let r_in_grid = *r < nrow;
            let c_in_grid = *c < ncol;

            r_in_grid && c_in_grid
        })
        .collect()
}

#[cfg(test)]
mod test {
    use super::*;

    fn create_reference_grid() -> Vec<Vec<i32>> {
        vec![vec![0; 10]; 10]
    }

    #[test]
    fn middle_of_no_where() {
        assert_eq!(adjacent_neighbors(&create_reference_grid(), (5, 5)), vec![
            (4, 5), // top
            (4, 6), // top-right
            (5, 6), // right
            (6, 6), // bottom-right
            (6, 5), // bottom
            (6, 4), // bottom-left
            (5, 4), // left
            (4, 4), // top-left
        ]);
    }

    #[test]
    fn top_left() {
        assert_eq!(adjacent_neighbors(&create_reference_grid(), (0, 0)), vec![
            (0, 1), // right
            (1, 1), // bottom-right
            (1, 0), // bottom
        ]);
    }

    #[test]
    fn bottom_left() {
        assert_eq!(adjacent_neighbors(&create_reference_grid(), (9, 0)), vec![
            (8, 0), // top
            (8, 1), // top-right
            (9, 1), // right
        ]);
    }

    #[test]
    fn top_right() {
        assert_eq!(adjacent_neighbors(&create_reference_grid(), (0, 9)), vec![
            (1, 9), // bottom
            (1, 8), // bottom-left
            (0, 8), // left
        ]);
    }

    #[test]
    fn bottom_right() {
        assert_eq!(adjacent_neighbors(&create_reference_grid(), (9, 9)), vec![
            (8, 9), // top
            (9, 8), // left
            (8, 8), // top-left
        ]);
    }
}
