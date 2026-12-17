use counter::Counter;

macros::aoc!();

#[derive(PartialEq, Eq, Clone, Copy, Hash)]
pub(crate) enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

struct Input {
    pub(crate) colors: Vec<Color>,
}

impl FromStr for Input {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        parser!(
            rule color: Color = {
                "r" => Color::Red,
                "o" => Color::Orange,
                "y" => Color::Yellow,
                "g" => Color::Green,
                "b" => Color::Blue,
                "v" => Color::Violet
            };

            colors:line(color+)
                => Self { colors }
        )
        .parse(text)
    }
}

#[part]
fn part_one(
    input: Input,
    [
        Sample {
            input: "obbvb",
            expected: "16",
        },
        Sample {
            input: "roygbv",
            expected: "11",
        },
        Sample {
            input: "vbgyor",
            expected: "30",
        },
        Sample {
            input: "vvvvvv",
            expected: "35",
        },
    ]: [Sample],
) {
    let mut total_steps = 0usize;

    let order =
        [Color::Red, Color::Orange, Color::Yellow, Color::Green, Color::Blue, Color::Violet];

    let mut current = Color::Red;

    for color in input.colors.iter() {
        let current_position = order.iter().position(|c| *c == current).unwrap();
        let next_position = order.iter().position(|c| c == color).unwrap();

        if let Some(diff) = next_position.checked_sub(current_position)
            && diff > 0
        {
            total_steps += diff;
        } else {
            let color_length = order.len();
            let this_iteration = color_length - current_position - 1;

            total_steps += this_iteration + next_position + 1;
        }

        let cl_clone = *color;
        current = cl_clone;
    }

    total_steps
}

#[part]
fn part_two(
    input: Input,
    [
        Sample {
            input: "rybryb",
            expected: "32",
        },
        Sample {
            input: "vrvbvg",
            expected: "33",
        },
        Sample {
            input: "groovyyoyo",
            expected: "55",
        },
        Sample {
            input: "roygbvroygbvroygbv",
            expected: "103",
        },
    ]: [Sample],
) {
    let order =
        [Color::Red, Color::Orange, Color::Yellow, Color::Green, Color::Blue, Color::Violet];

    // re-order:
    //
    // so basically: red first, then furthest colors gradually to the first
    // since the opcode is for the _next_ occurence of color.
    // - red -> red is 6 - a new cycle on the [`order`] array.
    // - red -> vio is 5
    // hence the erratic ordering.
    let counter = input.colors.iter().collect::<Counter<_>>();
    let mut new_order: Vec<Color> = vec![];

    for _ in 0..counter[&Color::Red] {
        new_order.push(Color::Red);
    }

    for _ in 0..counter[&Color::Violet] {
        new_order.push(Color::Violet);
    }

    for _ in 0..counter[&Color::Blue] {
        new_order.push(Color::Blue);
    }

    for _ in 0..counter[&Color::Green] {
        new_order.push(Color::Green);
    }

    for _ in 0..counter[&Color::Yellow] {
        new_order.push(Color::Yellow);
    }

    for _ in 0..counter[&Color::Orange] {
        new_order.push(Color::Orange);
    }
    //

    let mut total_steps = 0usize;
    let mut current = Color::Red;

    for color in new_order.iter() {
        let current_position = order.iter().position(|c| *c == current).unwrap();
        let next_position = order.iter().position(|c| c == color).unwrap();

        if let Some(diff) = next_position.checked_sub(current_position)
            && diff > 0
        {
            total_steps += diff;
        } else {
            let color_length = order.len();
            let this_iteration = color_length - current_position - 1;

            total_steps += this_iteration + next_position + 1;
        }

        let cl_clone = *color;
        current = cl_clone;
    }

    total_steps
}
