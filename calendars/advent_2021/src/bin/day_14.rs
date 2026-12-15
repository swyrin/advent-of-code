use std::collections::HashMap;

use aoc_prelude::itertools::{Itertools, MinMaxResult};
use macros::{AocInput, aoc, part};

#[derive(AocInput)]
struct Input {
    #[parse(section(line(upper+)))]
    pub(crate) seed_string: Vec<char>,

    #[parse(section(lines(upper+ " -> " upper)))]
    pub(crate) replacements: Vec<(Vec<char>, char)>,
}

aoc!();

#[part]
fn part_one(
    Input {
        seed_string,
        replacements,
    }: Input,
    [
        Sample {
            input:
                "NNCB

CH -> B
HH -> N
CB -> H
NH -> C
HB -> C
HC -> B
HN -> C
NN -> C
BH -> H
NC -> B
NB -> B
BN -> B
BB -> N
BC -> B
CC -> N
CN -> C",
            expected: "1588",
        },
    ]: [Sample],
) {
    // "bigram" -> count
    let mut bigrams: HashMap<String, usize> = HashMap::new();
    let mut chars_count = seed_string.iter().counts();

    let mut idx: usize = 0;
    let n = seed_string.len();
    let replacements: HashMap<Vec<char>, char> = HashMap::from_iter(replacements.clone());

    loop {
        if idx == n - 1 {
            break;
        }

        let this = idx;
        let next = idx + 1;

        let mut init = String::from(seed_string[this]);
        init.push(seed_string[next]);

        if let Some(count) = bigrams.get_mut(&init) {
            *count += 1;
        } else {
            bigrams.insert(init, 1);
        }

        idx += 1;
    }

    const STEP_COUNT: usize = 10;
    let mut step = 1;

    while step <= STEP_COUNT {
        let mut next_gen_bigrams: HashMap<String, usize> = HashMap::new();

        for (bigram, count) in &bigrams {
            let chars: Vec<char> = bigram.chars().collect();

            if let Some(chr) = replacements.get(&chars) {
                let characters: Vec<char> = bigram.chars().collect();

                let first = String::from(characters[0]);
                let second = characters[1];

                let mut pattern1 = first;
                pattern1.push(*chr);

                let mut pattern2 = chr.clone().to_string();
                pattern2.push(second);

                if let Some(existing_count) = next_gen_bigrams.get_mut(&pattern1) {
                    *existing_count += count;
                } else {
                    next_gen_bigrams.insert(pattern1, *count);
                }

                if let Some(existing_count) = next_gen_bigrams.get_mut(&pattern2) {
                    *existing_count += count;
                } else {
                    next_gen_bigrams.insert(pattern2, *count);
                }

                if let Some(ch_count) = chars_count.get_mut(chr) {
                    *ch_count += count;
                } else {
                    chars_count.insert(chr, *count);
                }
            }
        }

        step += 1;
        bigrams = next_gen_bigrams;

        // println!("After step {STEP_COUNT}:");
        // println!("{:?}", bigrams);
        // println!("{:?}", chars_count);
        // println!("total chars: {:?}", chars_count.values().sum::<usize>());
    }

    match chars_count.values().minmax() {
        MinMaxResult::MinMax(min, max) => max - min,
        _ => unreachable!(),
    }
}

#[part]
fn part_two(
    Input {
        seed_string,
        replacements,
    }: Input,
    [
        Sample {
            input:
                "NNCB

CH -> B
HH -> N
CB -> H
NH -> C
HB -> C
HC -> B
HN -> C
NN -> C
BH -> H
NC -> B
NB -> B
BN -> B
BB -> N
BC -> B
CC -> N
CN -> C",
            expected: "2188189693529",
        },
    ]: [Sample],
) {
    // "bigram" -> count
    let mut bigrams: HashMap<String, usize> = HashMap::new();
    let mut chars_count = seed_string.iter().counts();

    let mut idx: usize = 0;
    let n = seed_string.len();
    let replacements: HashMap<Vec<char>, char> = HashMap::from_iter(replacements.clone());

    loop {
        if idx == n - 1 {
            break;
        }

        let this = idx;
        let next = idx + 1;

        let mut init = String::from(seed_string[this]);
        init.push(seed_string[next]);

        if let Some(count) = bigrams.get_mut(&init) {
            *count += 1;
        } else {
            bigrams.insert(init, 1);
        }

        idx += 1;
    }

    const STEP_COUNT: usize = 40;
    let mut step = 1;

    while step <= STEP_COUNT {
        let mut next_gen_bigrams: HashMap<String, usize> = HashMap::new();

        for (bigram, count) in &bigrams {
            let chars: Vec<char> = bigram.chars().collect();

            if let Some(chr) = replacements.get(&chars) {
                let characters: Vec<char> = bigram.chars().collect();

                let first = String::from(characters[0]);
                let second = characters[1];

                let mut pattern1 = first;
                pattern1.push(*chr);

                let mut pattern2 = chr.clone().to_string();
                pattern2.push(second);

                if let Some(existing_count) = next_gen_bigrams.get_mut(&pattern1) {
                    *existing_count += count;
                } else {
                    next_gen_bigrams.insert(pattern1, *count);
                }

                if let Some(existing_count) = next_gen_bigrams.get_mut(&pattern2) {
                    *existing_count += count;
                } else {
                    next_gen_bigrams.insert(pattern2, *count);
                }

                if let Some(ch_count) = chars_count.get_mut(chr) {
                    *ch_count += count;
                } else {
                    chars_count.insert(chr, *count);
                }
            }
        }

        step += 1;
        bigrams = next_gen_bigrams;

        // println!("After step {STEP_COUNT}:");
        // println!("{:?}", bigrams);
        // println!("{:?}", chars_count);
        // println!("total chars: {:?}", chars_count.values().sum::<usize>());
    }

    match chars_count.values().minmax() {
        MinMaxResult::MinMax(min, max) => max - min,
        _ => unreachable!(),
    }
}
