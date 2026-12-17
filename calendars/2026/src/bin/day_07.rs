use std::collections::HashMap;
use std::ops::Add;

use good_lp::{ProblemVariables, Solution, SolverModel, Variable, constraint, microlp, variable};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Call {
    At(String, i32, i32),
    From(String, i32, i32, String),
    Between(String, String, String),
}

impl Call {
    pub fn key(&self) -> &str {
        match self {
            Call::At(s, _, _) => s,
            Call::From(s, _, _, _) => s,
            Call::Between(s, _, _) => s,
        }
    }
}

pub(crate) struct Input {
    calls: Vec<Call>,
}

impl FromStr for Input {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        parser!(
            rule call: Call = {
                v:string(alpha+) " is at " x:i32 "," y:i32 => Call::At(v, x, y),
                u:string(alpha+) " is " x:i32 "," y:i32 " from " v:string(alpha+) => Call::From(u, x, y, v),
                x:string(alpha+) " is between " u:string(alpha+) " and " v:string(alpha+) => Call::Between(x, u, v)
            };

            calls:lines(call)
                => Self { calls }
        ).parse(text)
    }
}

macros::aoc!();

/// Return the resolved coordinates from a point.
fn resolve_reverse(key: &str, table: &HashMap<&str, Vec<&Call>>) -> Option<(i32, i32)> {
    // if let Some((x, y)) = MEMORY.get(key) {
    //     return Some((*x, *y));
    // }

    if let Some(directives) = table.get(key) {
        let mut results: Vec<Option<(i32, i32)>> = vec![];

        'brute: for directive in directives {
            match directive {
                Call::At(_key, x, y) => {
                    results.push(Some((*x, *y)));

                    // pretty certain I think?
                    break 'brute;
                },

                Call::From(_key, dx, dy, target) => {
                    if let Some((tx, ty)) = resolve_reverse(target, table) {
                        results.push(Some((tx + dx, ty + dy)));
                    } else {
                        results.push(None);
                    }
                },

                Call::Between(_key, target1, target2) => {
                    if let Some((t1x, t1y)) = resolve_reverse(target1, table)
                        && let Some((t2x, t2y)) = resolve_reverse(target2, table)
                    {
                        let sx = t2x.add(t1x);
                        let sy = t2y.add(t1y);

                        results.push(Some((sx / 2, sy / 2)));
                    } else {
                        results.push(None);
                    }
                },
            }
        }

        let non_none_results: Vec<Option<(i32, i32)>> =
            results.iter().filter(|x| x.is_some()).copied().collect();

        if non_none_results.is_empty() {
            return None;
        }

        let value = *non_none_results.first().unwrap();

        return value;
    }

    None
}

#[part]
fn part_one(
    input: Input,
    [
        Sample {
            input:
                r"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B",
            expected: "10185,13797",
        },
    ]: [Sample],
) {
    let key = String::from("SHOVEL");

    let mut lookup: HashMap<&str, Vec<&Call>> = HashMap::new();

    for call in &input.calls {
        lookup.entry(call.key()).or_default().push(call);
    }

    match resolve_reverse(&key, &lookup) {
        Some((x, y)) => format!("{x},{y}"),
        None => {
            panic!("NO VALUE!!!");
        },
    }
}

//     [
//         Sample {
//             input: r"A is at 10606,13707
// B is +17,-161 from A
// C is -91,+60 from D
// E is at 10379,13888
// G is +0,-0 from H
// SHOVEL is between F and C
// F is at 9960,13817
// D is between E and B",
//             expected: "10185,13797",
//         },
//     ]: [Sample],
#[part]
fn part_two(input: Input) {
    let mut vars = ProblemVariables::new();

    // "key" -> coordinates.
    let mut points: HashMap<String, (Variable, Variable)> = HashMap::new();

    for call in &input.calls {
        let mut register = |name: &str| {
            points
                .entry(name.to_string())
                .or_insert_with(|| (vars.add(variable()), vars.add(variable())));
        };

        match call {
            Call::At(name, _, _) => register(name),
            Call::From(name, _, _, origin) => {
                register(name);
                register(origin);
            },
            Call::Between(name, a, b) => {
                register(name);
                register(a);
                register(b);
            },
        }
    }

    let mut problem = vars.minimise(0).using(microlp);

    for call in &input.calls {
        match call {
            Call::At(name, x, y) => {
                let (px, py) = points[name];

                problem.add_constraint(constraint!(px == *x));
                problem.add_constraint(constraint!(py == *y));
            },

            Call::From(name, dx, dy, origin) => {
                let (px, py) = points[name];
                let (ox, oy) = points[origin];

                problem.add_constraint(constraint!(px == ox + *dx));
                problem.add_constraint(constraint!(py == oy + *dy));
            },

            Call::Between(name, a, b) => {
                let (px, py) = points[name];
                let (ax, ay) = points[a];
                let (bx, by) = points[b];

                problem.add_constraint(constraint!(2 * px == ax + bx));
                problem.add_constraint(constraint!(2 * py == ay + by));
            },
        }
    }

    let solution = problem.solve().unwrap();

    let (x, y) = points["X"];

    format!("{},{}", solution.value(x), solution.value(y))
}
