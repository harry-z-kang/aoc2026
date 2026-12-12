use std::fs;

mod sat;

const RIGHT_FACING_CHARS: [char; 3] = ['-', 'F', 'L'];
const LEFT_FACING_CHARS: [char; 3] = ['-', '7', 'J'];
const UP_FACING_CHARS: [char; 3] = ['|', 'J', 'L'];
const DOWN_FACING_CHARS: [char; 3] = ['|', '7', 'F'];

const RIGHT_BLOCKING_CHARS: [char; 4] = ['F', 'L', '|', '#'];
const LEFT_BLOCKING_CHARS: [char; 4] = ['7', 'J', '|', '#'];
const UP_BLOCKING_CHARS: [char; 4] = ['L', 'J', '-', '#'];
const DOWN_BLOCKING_CHARS: [char; 4] = ['F', '7', '-', '#'];

const DIRECTION_DELTAS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

fn main() {
    let input = fs::read_to_string("day9/input.txt").unwrap();
    let mut map = parse_instructions(&input);

    let num_rows = map.len();
    let num_cols = map[0].len();

    map[0][0] = 'F';
    map[0][num_cols - 1] = '7';
    map[num_rows - 1][0] = 'L';
    map[num_rows - 1][num_cols - 1] = 'J';

    for col in 0..num_cols {
        if map[0][col] != '#' {
            continue;
        }

        if map[0][col - 1] == '.' {
            map[0][col - 1] = '7';
        }

        if map[0][col + 1] == '.' {
            map[0][col + 1] = 'F';
        }
    }

    for col in 0..num_cols {
        if map[num_rows - 1][col] != '#' {
            continue;
        }

        if map[num_rows - 1][col - 1] == '.' {
            map[num_rows - 1][col - 1] = 'J';
        }

        if map[num_rows - 1][col + 1] == '.' {
            map[num_rows - 1][col + 1] = 'L';
        }
    }

    for row in 0..num_rows {
        if map[row][0] != '#' {
            continue;
        }

        if map[row - 1][0] == '.' {
            map[row - 1][0] = 'L';
        }

        if map[row + 1][0] == '.' {
            map[row + 1][0] = 'F';
        }
    }

    for row in 0..num_rows {
        if map[row][num_cols - 1] != '#' {
            continue;
        }

        if map[row - 1][num_cols - 1] == '.' {
            map[row - 1][num_cols - 1] = 'J';
        }

        if map[row + 1][num_cols - 1] == '.' {
            map[row + 1][num_cols - 1] = '7';
        }
    }

    deduce_traces(&mut map);

    println!("Part 1: {}", calculate_time_to_print(&map));

    assert!(
        sat::find_single_loop(&mut map).expect("SAT solver failed"),
        "No single loop satisfies the map"
    );

    println!("Part 2: {}", calculate_time_to_print(&map));
}

fn calculate_time_to_print(map: &Vec<Vec<char>>) -> u64 {
    let mut total_time_us = 0;
    for row in 0..map.len() {
        for col in 0..map[0].len() {
            if map[row][col] == '.' || map[row][col] == '#' {
                continue;
            }

            let multiplier = 1 + row + col * 1000;
            let time_us = match map[row][col] {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => panic!("Unknown tile: {}", map[row][col]),
            };

            total_time_us += multiplier * time_us;
        }
    }

    total_time_us as u64
}

fn deduce_traces(map: &mut Vec<Vec<char>>) {
    loop {
        let mut changes = 0;
        for row in 0..map.len() {
            for col in 0..map[0].len() {
                if map[row][col] != '.' {
                    continue;
                }

                match deduce_trace(&map, row, col) {
                    Some(trace_char) => {
                        map[row][col] = trace_char;
                        changes += 1;
                    }
                    None => continue,
                }
            }
        }
        if changes == 0 {
            break;
        }
    }
}

fn deduce_trace(map: &Vec<Vec<char>>, row: usize, col: usize) -> Option<char> {
    let mut up_char = '-';
    if row > 0 {
        up_char = map[row - 1][col];
    }

    let mut down_char = '-';
    if row < map.len() - 1 {
        down_char = map[row + 1][col];
    }

    let mut left_char = '|';
    if col > 0 {
        left_char = map[row][col - 1];
    }

    let mut right_char = '|';
    if col < map[0].len() - 1 {
        right_char = map[row][col + 1];
    }

    if DOWN_FACING_CHARS.contains(&up_char) && RIGHT_FACING_CHARS.contains(&left_char) {
        return Some('J');
    }

    if DOWN_FACING_CHARS.contains(&up_char) && UP_FACING_CHARS.contains(&down_char) {
        return Some('|');
    }

    if DOWN_FACING_CHARS.contains(&up_char) && LEFT_FACING_CHARS.contains(&right_char) {
        return Some('L');
    }

    if RIGHT_FACING_CHARS.contains(&left_char) && UP_FACING_CHARS.contains(&down_char) {
        return Some('7');
    }

    if RIGHT_FACING_CHARS.contains(&left_char) && LEFT_FACING_CHARS.contains(&right_char) {
        return Some('-');
    }

    if UP_FACING_CHARS.contains(&down_char) && LEFT_FACING_CHARS.contains(&right_char) {
        return Some('F');
    }

    if (DOWN_FACING_CHARS.contains(&up_char) || up_char == '.')
        && (RIGHT_FACING_CHARS.contains(&left_char) || left_char == '.')
        && RIGHT_BLOCKING_CHARS.contains(&right_char)
        && DOWN_BLOCKING_CHARS.contains(&down_char)
    {
        return Some('J');
    }

    if (DOWN_FACING_CHARS.contains(&up_char) || up_char == '.')
        && (UP_FACING_CHARS.contains(&down_char) || down_char == '.')
        && LEFT_BLOCKING_CHARS.contains(&left_char)
        && RIGHT_BLOCKING_CHARS.contains(&right_char)
    {
        return Some('|');
    }

    if (DOWN_FACING_CHARS.contains(&up_char) || up_char == '.')
        && (LEFT_FACING_CHARS.contains(&right_char) || right_char == '.')
        && LEFT_BLOCKING_CHARS.contains(&left_char)
        && DOWN_BLOCKING_CHARS.contains(&down_char)
    {
        return Some('L');
    }

    if (RIGHT_FACING_CHARS.contains(&left_char) || left_char == '.')
        && (UP_FACING_CHARS.contains(&down_char) || down_char == '.')
        && RIGHT_BLOCKING_CHARS.contains(&right_char)
        && UP_BLOCKING_CHARS.contains(&up_char)
    {
        return Some('7');
    }

    if (RIGHT_FACING_CHARS.contains(&left_char) || left_char == '.')
        && (LEFT_FACING_CHARS.contains(&right_char) || right_char == '.')
        && DOWN_BLOCKING_CHARS.contains(&down_char)
        && UP_BLOCKING_CHARS.contains(&up_char)
    {
        return Some('-');
    }

    if (UP_FACING_CHARS.contains(&down_char) || down_char == '.')
        && (LEFT_FACING_CHARS.contains(&right_char) || right_char == '.')
        && UP_BLOCKING_CHARS.contains(&up_char)
        && LEFT_BLOCKING_CHARS.contains(&left_char)
    {
        return Some('F');
    }

    return None;
}

fn parse_instructions(input: &str) -> Vec<Vec<char>> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect()
}
