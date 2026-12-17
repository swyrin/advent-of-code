#[derive(Debug, Clone)]
struct Board {
    area: usize,
    piece_counts: Vec<usize>,
}

struct Input {
    pieces: Vec<(usize, Vec<String>)>,
    boards: Vec<Board>,
}

impl FromStr for Input {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        parser!(
            pieces:sections(
                line(usize ":")
                lines(string(char_of(".#")+))
            )
            boards:section(lines(
                width:usize "x" height:usize ": "
                piece_counts:repeat_sep(usize, " ")
                    => Board {
                        area: width * height,
                        piece_counts,
                    }
            ))
                => Self { pieces, boards }
        )
        .parse(text)
    }
}

impl Input {
    fn brick_areas(&self) -> Vec<usize> {
        self.pieces
            .iter()
            .map(|(_, rows)| {
                rows.iter()
                    .map(|row| row.chars().filter(|&character| character == '#').count())
                    .sum()
            })
            .collect()
    }
}

// Eric put a troll problem.
macros::aoc!();

#[part]
fn part_one(
    input: Input,
    [
        Sample {
            input:
                "0:
###
##.
##.

1:
###
##.
.##

2:
.##
###
##.

3:
##.
###
##.

4:
###
#..
###

5:
###
.#.
###

4x4: 0 0 0 0 2 0
12x5: 1 0 1 0 2 2
12x5: 1 0 1 0 3 2",
            expected: "3",
        },
    ]: [Sample],
) {
    let Input {
        boards, ..
    } = &input;

    let brick_areas = input.brick_areas();

    boards
        .iter()
        .filter(|board| {
            let required_area = board
                .piece_counts
                .iter()
                .zip(&brick_areas)
                .map(|(piece_count, brick_area)| piece_count * brick_area)
                .sum::<usize>();
            board.area > required_area
        })
        .count()
}
