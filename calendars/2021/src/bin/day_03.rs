use counter::Counter;
use pathfinding::matrix::Matrix;

struct Input {
    pub(crate) metrics: Vec<Vec<usize>>,
}

impl FromStr for Input {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        parser!(metrics:lines(digit_bin+) => Self { metrics }).parse(text)
    }
}

/// The columns of `rows`, as rows.
fn transpose2(rows: Vec<Vec<usize>>) -> Vec<Vec<usize>> {
    let matrix = Matrix::from_rows(rows).expect("rows of equal length");

    matrix.transposed().iter().map(<[usize]>::to_vec).collect()
}

/// Read big-endian bits, most significant first.
fn bin_convert_to_dec_be(bits: &[usize]) -> usize {
    bits.iter().fold(0, |number, &bit| (number << 1) | bit)
}

macros::aoc!();

#[part]
fn part_one(
    input: Input,
    [
        Sample {
            input: "00100
11110
10110
10111
10101
01111
00111
11100
10000
11001
00010
01010",
            expected: "198",
        },
    ]: [Sample],
) {
    let transposed = transpose2(input.metrics.clone());

    let mut gamma_binaries: Vec<usize> = vec![];
    let mut epsil_binaries: Vec<usize> = vec![];

    for row in transposed {
        let counter = row.iter().collect::<Counter<_>>();

        let n0 = counter[&0usize];
        let n1 = counter[&1usize];

        if n1 >= n0 {
            gamma_binaries.push(1);
            epsil_binaries.push(0);
        } else {
            gamma_binaries.push(0);
            epsil_binaries.push(1);
        }
    }

    let gamma = bin_convert_to_dec_be(&gamma_binaries);
    let epsil = bin_convert_to_dec_be(&epsil_binaries);

    gamma * epsil
}

#[part]
fn part_two(
    input: Input,
    [
        Sample {
            input: "00100
11110
10110
10111
10101
01111
00111
11100
10000
11001
00010
01010",
            expected: "230",
        },
    ]: [Sample],
) {
    let transposed = transpose2(input.metrics.clone());

    let mut position = 0;
    let zeroth = transposed[0].clone();
    let counter = zeroth.iter().collect::<Counter<_>>();
    let n0 = counter[&0usize];
    let n1 = counter[&1usize];

    let mut o2: Vec<Vec<usize>> = vec![];
    let mut co2: Vec<Vec<usize>> = vec![];
    let dominant_value = if n1 >= n0 { 1 } else { 0 };

    for (index, val) in transposed[position].iter().enumerate() {
        let x = input.metrics.get(index).unwrap();

        if *val == dominant_value {
            o2.push(x.to_vec());
        } else {
            co2.push(x.to_vec());
        }
    }

    position = 1;

    while o2.len() > 1 {
        let temp_o2 = o2.clone();
        let transposed = transpose2(temp_o2.clone());

        let nth = transposed[position].clone();
        let counter = nth.iter().collect::<Counter<_>>();
        let n0 = counter[&0usize];
        let n1 = counter[&1usize];
        let dominant_value = if n1 >= n0 { 1 } else { 0 };

        let mut filtered_o2: Vec<Vec<usize>> = vec![];

        for (index, val) in nth.iter().enumerate() {
            let x = temp_o2.get(index).unwrap();

            if *val == dominant_value {
                filtered_o2.push(x.to_vec());
            }
        }

        position += 1;
        o2 = filtered_o2;
    }

    position = 1;

    while co2.len() > 1 {
        let temp_co2 = co2.clone();
        let transposed = transpose2(temp_co2.clone());

        let nth = transposed[position].clone();
        let counter = nth.iter().collect::<Counter<_>>();
        let n0 = counter[&0usize];
        let n1 = counter[&1usize];
        let least_dominant_value = if n0 <= n1 { 0 } else { 1 };

        let mut filtered_co2: Vec<Vec<usize>> = vec![];

        for (index, val) in nth.iter().enumerate() {
            let x = temp_co2.get(index).unwrap();

            if *val == least_dominant_value {
                filtered_co2.push(x.to_vec());
            }
        }

        position += 1;
        co2 = filtered_co2;
    }

    let gamma = bin_convert_to_dec_be(&o2[0]);
    let epsil = bin_convert_to_dec_be(&co2[0]);

    gamma * epsil
}
