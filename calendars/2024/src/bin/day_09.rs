struct Input {
    disk_map: Vec<usize>,
}

impl FromStr for Input {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        parser!(disk_map:line(digit+) => Self { disk_map }).parse(text)
    }
}

fn expand(disk_map: &[usize]) -> Vec<Option<u64>> {
    disk_map
        .iter()
        .copied()
        .enumerate()
        .flat_map(|(index, length)| {
            let entry = (index % 2 == 0).then_some((index / 2) as u64);
            std::iter::repeat_n(entry, length)
        })
        .collect()
}

fn checksum(disk: &[Option<u64>]) -> u128 {
    disk.iter()
        .enumerate()
        .filter_map(|(index, file_id)| file_id.map(|file_id| index as u128 * u128::from(file_id)))
        .sum()
}

macros::aoc!();

#[part]
fn part_one(
    input: Input,
    [
        Sample {
            input: "2333133121414131402",
            expected: "1928",
        },
    ]: [Sample],
) {
    let mut disk = expand(&input.disk_map);

    if !disk.is_empty() {
        let mut left = 0;
        let mut right = disk.len() - 1;

        while left < right {
            while left < disk.len() && disk[left].is_some() {
                left += 1;
            }
            while right > 0 && disk[right].is_none() {
                right -= 1;
            }
            if left >= right {
                break;
            }

            disk[left] = disk[right].take();
        }
    }

    checksum(&disk)
}

#[part]
fn part_two(
    input: Input,
    [
        Sample {
            input: "2333133121414131402",
            expected: "2858",
        },
    ]: [Sample],
) {
    let mut disk = expand(&input.disk_map);
    let file_count = input.disk_map.len().div_ceil(2);

    for file_id in (0..file_count).rev().map(|file_id| file_id as u64) {
        let Some(start) = disk.iter().position(|&entry| entry == Some(file_id)) else {
            continue;
        };
        let length = disk[start..].iter().take_while(|&&entry| entry == Some(file_id)).count();
        let Some(destination) =
            disk[..start].windows(length).position(|window| window.iter().all(Option::is_none))
        else {
            continue;
        };

        for offset in 0..length {
            disk[destination + offset] = Some(file_id);
            disk[start + offset] = None;
        }
    }

    checksum(&disk)
}
