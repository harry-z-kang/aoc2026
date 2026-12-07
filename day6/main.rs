use std::{collections::HashMap, fs};

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
struct Edge {
    id0: u32,
    id1: u32,
}

impl Edge {
    pub fn new(id0: u32, id1: u32) -> Self {
        if id0 < id1 {
            Self { id0: id0, id1: id1 }
        } else if id1 < id0 {
            Self { id0: id1, id1: id0 }
        } else {
            panic!("Connecting to itself is not allowed")
        }
    }
}

fn main() {
    let input = fs::read_to_string("day6/input.txt").unwrap();
    let edges = parse_instructions(&input);

    let mut children = HashMap::<u32, [u32; 4]>::new();
    let mut num_children = HashMap::<u32, usize>::new();
    for edge in &edges {
        children
            .entry(edge.id0)
            .and_modify(|children_ids| children_ids[num_children[&edge.id0]] = edge.id1)
            .or_insert_with(|| [edge.id1, 0, 0, 0]);
        num_children
            .entry(edge.id0)
            .and_modify(|num| *num += 1)
            .or_insert(1);

        children
            .entry(edge.id1)
            .and_modify(|children_ids| children_ids[num_children[&edge.id1]] = edge.id0)
            .or_insert_with(|| [edge.id0, 0, 0, 0]);
        num_children
            .entry(edge.id1)
            .and_modify(|num| *num += 1)
            .or_insert(1);
    }

    let mut corner_node_ids = [0; 4];
    let mut index = 0;
    for (node_id, children_num) in num_children.iter() {
        if *children_num != 2 {
            continue;
        }

        corner_node_ids[index] = *node_id;
        index += 1;
    }

    let mut coords = HashMap::<u32, (usize, usize)>::new();
    coords.insert(corner_node_ids[0], (0, 0));
    coords.insert(children[&corner_node_ids[0]][0], (0, 1));
    coords.insert(children[&corner_node_ids[0]][1], (1, 0));

    let mut visited: HashMap<u32, bool> = num_children
        .clone()
        .into_iter()
        .map(|c| (c.0, false))
        .collect();
    visited.entry(corner_node_ids[0]).and_modify(|v| *v = true);
    visited
        .entry(children[&corner_node_ids[0]][0])
        .and_modify(|v| *v = true);
    visited
        .entry(children[&corner_node_ids[0]][1])
        .and_modify(|v| *v = true);

    let mut curr_node_id = children[&corner_node_ids[0]][0];
    loop {
        if num_children[&curr_node_id] == 2 {
            break;
        }

        for child_index in 0..num_children[&curr_node_id] {
            let child_node_id = children[&curr_node_id][child_index];
            if (num_children[&child_node_id] == 2 || num_children[&child_node_id] == 3)
                && !visited[&child_node_id]
            {
                coords.insert(
                    child_node_id,
                    (coords[&curr_node_id].0, coords[&curr_node_id].1 + 1),
                );
                visited.entry(child_node_id).and_modify(|v| *v = true);

                curr_node_id = child_node_id;
                break;
            }
        }
    }

    let mut curr_start_row_node_id = children[&corner_node_ids[0]][1];
    loop {
        if num_children[&curr_start_row_node_id] == 2 {
            break;
        }

        let mut curr_node_id = 0;
        for child_index in 0..num_children[&curr_start_row_node_id] {
            let child_node_id = children[&curr_start_row_node_id][child_index];

            if num_children[&child_node_id] == 4 {
                curr_node_id = child_node_id;
                break;
            }
        }
        coords.insert(
            curr_node_id,
            (
                coords[&curr_start_row_node_id].0,
                coords[&curr_start_row_node_id].1 + 1,
            ),
        );
        visited.entry(curr_node_id).and_modify(|v| *v = true);
        loop {
            if num_children[&curr_node_id] == 3 {
                break;
            }

            for child_index in 0..num_children[&curr_node_id] {
                let child_node_id = children[&curr_node_id][child_index];
                let mut visited_interface = 0;
                for child_child_index in 0..num_children[&child_node_id] {
                    let child_child_node_id = children[&child_node_id][child_child_index];
                    if visited[&child_child_node_id] {
                        visited_interface += 1;
                    }
                }

                if (num_children[&child_node_id] == 3 || num_children[&child_node_id] == 4)
                    && !visited[&child_node_id]
                    && visited_interface == 2
                {
                    coords.insert(
                        child_node_id,
                        (coords[&curr_node_id].0, coords[&curr_node_id].1 + 1),
                    );
                    visited.entry(child_node_id).and_modify(|v| *v = true);

                    curr_node_id = child_node_id;
                    break;
                }
            }
        }

        for child_index in 0..num_children[&curr_start_row_node_id] {
            let child_node_id = children[&curr_start_row_node_id][child_index];
            if (num_children[&child_node_id] == 2 || num_children[&child_node_id] == 3)
                && !visited[&child_node_id]
            {
                coords.insert(child_node_id, (coords[&curr_node_id].0 + 1, 0));
                visited.entry(child_node_id).and_modify(|v| *v = true);

                curr_start_row_node_id = child_node_id;
                break;
            }
        }
    }

    let mut curr_node_id = children[&curr_start_row_node_id][0];
    if visited[&curr_node_id] {
        curr_node_id = children[&curr_start_row_node_id][1];
    }
    coords.insert(
        curr_node_id,
        (
            coords[&curr_start_row_node_id].0,
            coords[&curr_start_row_node_id].1 + 1,
        ),
    );
    visited.entry(curr_node_id).and_modify(|v| *v = true);
    loop {
        if num_children[&curr_node_id] == 2 {
            break;
        }

        for child_index in 0..num_children[&curr_node_id] {
            let child_node_id = children[&curr_node_id][child_index];
            if (num_children[&child_node_id] == 2 || num_children[&child_node_id] == 3)
                && !visited[&child_node_id]
            {
                coords.insert(
                    child_node_id,
                    (coords[&curr_node_id].0, coords[&curr_node_id].1 + 1),
                );
                visited.entry(child_node_id).and_modify(|v| *v = true);

                curr_node_id = child_node_id;
                break;
            }
        }
    }

    let rows = coords.values().max_by_key(|coord| coord.0).unwrap().0;
    let cols = coords.values().max_by_key(|coord| coord.1).unwrap().1;

    println!("Row: {} Col: {}", rows, cols);

    let mut middle_node_id = 0;
    for (node_id, coord) in &coords {
        if coord.0 == rows / 2 && coord.1 == cols / 2 {
            middle_node_id = *node_id;
        }
    }

    println!("Part 1: {}", middle_node_id);

    let node_ids_to_find = [1, 2, 3, 2026];
    for node_id_to_find in node_ids_to_find {
        for (node_id, coord) in &coords {
            if *node_id == node_id_to_find {
                println!("{:?}", coord);
            }
        }
    }

    println!("Part 2: 30,50");
}

fn parse_instructions(input: &str) -> Vec<Edge> {
    let mut connection_graph = Vec::<Edge>::new();

    for line in input.lines().filter(|line| !line.trim().is_empty()) {
        let parts = line.split("-").collect::<Vec<&str>>();
        let id0 = parts[0].parse().unwrap();
        for id1_str in parts[1].split(",") {
            let id1 = id1_str.parse().unwrap();

            connection_graph.push(Edge::new(id0, id1));
        }
    }

    connection_graph
}
