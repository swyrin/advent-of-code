use macros::{AocInput, aoc, part};

aoc!();

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub(crate) enum Color {
    Unknown,
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

#[derive(AocInput)]
pub(crate) struct Input {
    #[parse(
        rule color: Color = {
            "?" => Color::Unknown,
            "r" => Color::Red,
            "o" => Color::Orange,
            "y" => Color::Yellow,
            "g" => Color::Green,
            "b" => Color::Blue,
            "v" => Color::Violet
        };
        lines(color+)
    )]
    sequences: Vec<Vec<Color>>,
}

#[part]
fn part_one(
    Input {
        sequences,
    }: Input,
    [
        Sample {
            input: r"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???",
            expected: "16",
        },
    ]: [Sample],
) {
    let mut count = 0;

    's: for seq in sequences {
        'chunk_test: for chunk_size in 1..=seq.len() {
            let mut seq_part = seq[0..chunk_size].to_vec();

            let remains: Vec<Color> = seq.iter().skip(chunk_size).copied().collect::<Vec<Color>>();

            let chunks: Vec<Vec<Color>> =
                remains.chunks(chunk_size).map(|chunk| chunk.to_vec()).collect();

            for chunk in chunks {
                // try to "bring back" the colors from the chunk
                for (i, color) in chunk.iter().enumerate() {
                    if *seq_part.get(i).unwrap() == Color::Unknown {
                        seq_part[i] = *color;
                    }
                }

                for (in_reference_seq, in_chunk) in seq_part.iter().zip(chunk.iter()) {
                    let is_match = *in_reference_seq == Color::Unknown
                        || *in_chunk == Color::Unknown
                        || in_reference_seq == in_chunk;

                    if !is_match {
                        continue 'chunk_test;
                    }
                }
            }

            // dbg!(seq);
            // dbg!(seq_part);
            // dbg!(chunk_size);
            // println!();
            count += chunk_size;
            continue 's;
        }
    }

    count
}

#[part]
fn part_two(
    Input {
        sequences,
    }: Input,
    [
        Sample {
            input:
                r"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r",
            expected: "16",
        },
    ]: [Sample],
) {
    let mut count = 0;

    // peak laziness
    let sequences = vec![sequences.clone().iter().flatten().copied().collect::<Vec<_>>()];

    's: for seq in sequences {
        'chunk_test: for chunk_size in 1..=seq.len() {
            let mut seq_part = seq[0..chunk_size].to_vec();

            let remains: Vec<Color> = seq.iter().skip(chunk_size).copied().collect::<Vec<Color>>();

            let chunks: Vec<Vec<Color>> =
                remains.chunks(chunk_size).map(|chunk| chunk.to_vec()).collect();

            for chunk in chunks {
                // try to "bring back" the colors from the chunk
                for (i, color) in chunk.iter().enumerate() {
                    if *seq_part.get(i).unwrap() == Color::Unknown {
                        seq_part[i] = *color;
                    }
                }

                for (in_reference_seq, in_chunk) in seq_part.iter().zip(chunk.iter()) {
                    let is_match = *in_reference_seq == Color::Unknown
                        || *in_chunk == Color::Unknown
                        || in_reference_seq == in_chunk;

                    if !is_match {
                        continue 'chunk_test;
                    }
                }
            }

            // dbg!(seq);
            // dbg!(seq_part);
            // dbg!(chunk_size);
            // println!();
            count += chunk_size;
            continue 's;
        }
    }

    count
}
