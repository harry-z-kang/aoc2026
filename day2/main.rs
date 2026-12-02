use std::{char, collections::HashMap, fs};

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() {
    let input = fs::read_to_string("day2/input.txt").unwrap();
    let program = parse_instructions(&input);

    let mut total_distance = 0;
    let mut current_index = 1;

    for target_waypoint in program.iter() {
        while WAYPOINTS[current_index] != *target_waypoint {
            advance(&mut current_index, &mut total_distance);
        }
        advance(&mut current_index, &mut total_distance);
    }

    println!("Part 1: {:?}", total_distance);

    let mut waypoint_counts: HashMap<char, i32> = HashMap::new();
    for target_waypoint in program.iter() {
        match waypoint_counts.get_mut(&target_waypoint) {
            Some(count) => *count += 1,
            None => {
                waypoint_counts.insert(*target_waypoint, 1);
            }
        }
    }

    let mut total_distance = 0;
    let mut current_index = 0;
    while waypoint_counts.values().any(|x| *x > 0) {
        for farthest_distance in (1..=WAYPOINTS.len()).rev() {
            let farthest_char = WAYPOINTS[(current_index + farthest_distance) % WAYPOINTS.len()];
            match waypoint_counts.get_mut(&farthest_char) {
                Some(count) => {
                    if *count == 0 {
                        continue;
                    }
                    *count -= 1;
                    total_distance += farthest_distance;
                    current_index = (current_index + farthest_distance) % WAYPOINTS.len();
                    break;
                }
                None => continue,
            }
        }
    }

    println!("Part 2: {:?}", total_distance);
}

fn advance(current_index: &mut usize, total_distance: &mut i32) {
    *total_distance += 1;
    *current_index = (*current_index + 1) % WAYPOINTS.len();
}

fn parse_instructions(input: &str) -> Vec<char> {
    let program_string: Vec<&str> = input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();

    program_string[0].chars().collect()
}
