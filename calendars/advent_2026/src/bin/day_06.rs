use aoc_prelude::petgraph::graphmap::UnGraphMap;
use macros::{AocInput, aoc, part};

pub(crate) struct Connection {
    from: usize,
    to: Vec<usize>,
}

#[derive(AocInput)]
pub(crate) struct Input {
    #[parse(
        lines({
            from:usize "-" to:repeat_sep(usize, ',') => Connection { from , to },
        })
    )]
    connections: Vec<Connection>,
}

aoc!();

#[part]
fn part_one(
    Input {
        connections,
    }: Input,
    [
        Sample {
            input: r"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
            expected: "6",
        },
    ]: [Sample],
) {
    let mut g: UnGraphMap<usize, ()> = UnGraphMap::new();

    for conn in connections {
        for to in conn.to.iter() {
            g.add_edge(conn.from, *to, ());
        }
    }

    loop {
        let to_delete = g
            .nodes()
            .filter(|node| {
                let deg = g.neighbors(*node).count();

                // 2 is corner, 3 is border
                deg == 3 || deg == 2
            })
            .collect::<Vec<_>>();

        if to_delete.is_empty() {
            break;
        }

        for node_to_delete in to_delete {
            g.remove_node(node_to_delete);
        }
    }

    match g.nodes().next() {
        Some(x) => x,
        None => panic!("Invariant."),
    }
}
