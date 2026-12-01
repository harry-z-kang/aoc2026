use std::{collections::HashMap, fs};

fn main() {
    let input = fs::read_to_string("day1/input.txt").unwrap();
    let container_ids = parse_instructions(&input);

    let mut id_occurences: HashMap<i32, i32> = HashMap::new();
    for container_id in container_ids.iter() {
        match id_occurences.get_mut(container_id) {
            Some(occurence) => *occurence += 1,
            None => {
                id_occurences.insert(*container_id, 1);
            }
        }
    }
    let mut id_occurences_array: Vec<_> = id_occurences.iter().collect();
    id_occurences_array.sort_by_key(|a| a.1);

    let mut product = 1;
    for (container_id, _occurence) in
        id_occurences_array[id_occurences_array.len() - 4..id_occurences_array.len() - 1].iter()
    {
        product *= **container_id
    }
    println!("Part 1: {:?}", product);

    let mut product = 1;
    for (container_id, _occurence) in id_occurences_array[0..3].iter() {
        product *= **container_id
    }
    println!("Part 2: {:?}", product);
}

fn parse_instructions(input: &str) -> Vec<i32> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.parse().unwrap())
        .collect()
}
