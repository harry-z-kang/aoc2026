use std::fs;

fn main() {
    let input = fs::read_to_string("day3/input.txt").unwrap();
    let map = parse_instructions(&input);

    let mut found_squares = 0;
    for row in 0..map.len() {
        for col in 0..map[0].len() {
            match map[row][col] {
                '#' => found_squares += find_squares(&map, row, col, false),
                '.' => continue,
                _ => panic!("Unknown character {}", map[row][col]),
            }
        }
    }

    println!("Part 1: {:?}", found_squares);

    let mut found_squares = 0;
    for row in 0..map.len() {
        for col in 0..map[0].len() {
            match map[row][col] {
                '#' => found_squares += find_squares(&map, row, col, true),
                '.' => continue,
                _ => panic!("Unknown character {}", map[row][col]),
            }
        }
    }

    println!("Part 2: {:?}", found_squares);
}

fn can_form_square(
    map: &Vec<Vec<char>>,
    row0: usize,
    col0: usize,
    row1: usize,
    col1: usize,
) -> bool {
    let upper_left_corner_row = row0;
    let upper_left_corner_col = col0;

    assert_eq!(map[upper_left_corner_row][upper_left_corner_col], '#');

    let lower_left_corner_row = row1;
    let lower_left_corner_col = col1;

    if map[lower_left_corner_row][lower_left_corner_col] == '.' {
        return false;
    }

    assert_eq!(map[lower_left_corner_row][lower_left_corner_col], '#');

    let row_diff = row1 - row0;
    let col_diff = col0 - col1;

    let lower_right_corner_row = lower_left_corner_row + col_diff;
    let lower_right_corner_col = lower_left_corner_col + row_diff;

    if lower_right_corner_row >= map.len() || lower_right_corner_col >= map[0].len() {
        return false;
    }

    if map[lower_right_corner_row][lower_right_corner_col] == '.' {
        return false;
    }

    let upper_right_corner_row = row0 + col_diff;
    let upper_right_corner_col = col0 + row_diff;

    if upper_right_corner_row >= map.len() || upper_right_corner_col >= map[0].len() {
        return false;
    }

    if map[upper_right_corner_row][upper_right_corner_col] == '.' {
        return false;
    }

    assert_eq!(map[upper_right_corner_row][upper_right_corner_col], '#');

    return true;
}

fn find_squares(map: &Vec<Vec<char>>, row: usize, col: usize, rotation: bool) -> i32 {
    if row == map.len() - 1 || col == map[0].len() - 1 {
        return 0;
    }

    let mut found_squres = 0;

    for row_diff in 1..map.len() - row {
        if rotation {
            for col1 in 0..=col {
                if !can_form_square(map, row, col, row + row_diff, col1) {
                    continue;
                }
                found_squres += 1;
            }
        } else {
            if !can_form_square(map, row, col, row + row_diff, col) {
                continue;
            }
            found_squres += 1;
        }
    }

    found_squres
}

fn parse_instructions(input: &str) -> Vec<Vec<char>> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.chars().collect())
        .collect()
}
