use pathfinding::matrix::Matrix;

struct Input {
    pub(crate) calls: Vec<i32>,
    pub(crate) boards: Vec<Vec<Vec<i32>>>,
}

impl FromStr for Input {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        parser!(
            calls:section(line(repeat_sep(i32, ",")))
            boards:sections(lines(repeat_sep(" " * n:i32 => n, " ")))
                => Self { calls, boards }
        )
        .parse(text)
    }
}

const MARKER: i32 = -1;

fn is_valid_bingo(board: Vec<Vec<i32>>) -> bool {
    let winning_pattern = vec![MARKER, MARKER, MARKER, MARKER, MARKER];

    for row in board.iter() {
        if *row == winning_pattern {
            return true;
        }
    }

    let transposed = Matrix::from_rows(board).expect("rows of equal length").transposed();

    for row in transposed.iter() {
        if *row == winning_pattern[..] {
            return true;
        }
    }

    false
}

macros::aoc!();

#[part]
fn part_one(
    input: Input,
    [
        Sample {
            input:
                "7,4,9,5,11,17,23,2,0,14,21,24,10,16,13,6,15,25,12,22,18,20,8,19,3,26,1

22 13 17 11  0
 8  2 23  4 24
21  9 14 16  7
 6 10  3 18  5
 1 12 20 15 19

 3 15  0  2 22
 9 18 13 17  5
19  8  7 25 23
20 11 10 24  4
14 21 16 12  6

14 21 17 24  4
10 16 15  9 19
18  8 23 26 20
22 11 13  6  5
 2  0 12  3  7",
            expected: "4512",
        },
    ]: [Sample],
) {
    let mut boards = input.boards;
    for call in input.calls {
        for board in boards.iter_mut() {
            for row in board.iter_mut() {
                for number in row.iter_mut() {
                    if *number == call {
                        *number = MARKER;
                    }
                }
            }

            if is_valid_bingo(board.to_vec()) {
                let winning_call = call;
                let unmarked_sum: i32 =
                    board.iter().flat_map(|x| x.iter()).filter(|x| **x != MARKER).sum();

                let result = winning_call * unmarked_sum;

                return result;
            }
        }
    }

    panic!("How did we get here?")
}

#[part]
fn part_two(
    input: Input,
    [
        Sample {
            input:
                "7,4,9,5,11,17,23,2,0,14,21,24,10,16,13,6,15,25,12,22,18,20,8,19,3,26,1

22 13 17 11  0
 8  2 23  4 24
21  9 14 16  7
 6 10  3 18  5
 1 12 20 15 19

 3 15  0  2 22
 9 18 13 17  5
19  8  7 25 23
20 11 10 24  4
14 21 16 12  6

14 21 17 24  4
10 16 15  9 19
18  8 23 26 20
22 11 13  6  5
 2  0 12  3  7",
            expected: "1924",
        },
    ]: [Sample],
) {
    let mut boards = input.boards;
    let mut winning_boards: Vec<usize> = vec![];
    let board_count = boards.len();

    for call in input.calls {
        for (board_index, board) in boards.iter_mut().enumerate() {
            if winning_boards.contains(&board_index) {
                continue;
            }

            for row in board.iter_mut() {
                for number in row.iter_mut() {
                    if *number == call {
                        *number = MARKER;
                    }
                }
            }

            if is_valid_bingo(board.to_vec()) {
                if winning_boards.len() < board_count - 1 {
                    winning_boards.push(board_index);
                } else {
                    let winning_call = call;
                    let unmarked_sum: i32 =
                        board.iter().flat_map(|x| x.iter()).filter(|x| **x != MARKER).sum();

                    let result = winning_call * unmarked_sum;

                    return result;
                }
            }
        }
    }

    panic!("How did we get here?")
}
