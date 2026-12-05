use std::{collections::HashSet, fs};

fn main() {
    let input = fs::read_to_string("day5/input.txt").unwrap();
    let buttons = parse_instructions(&input);

    let mut reachable_numbers = HashSet::<i32>::new();
    reachable_numbers.insert(0);
    for _ in 0..3 {
        let mut current_iteration_reachable_numbers = HashSet::<i32>::new();
        for reachable_number in &reachable_numbers {
            for button in &buttons {
                current_iteration_reachable_numbers
                    .insert(press_button(*reachable_number, *button));
            }
        }
        reachable_numbers = reachable_numbers
            .union(&current_iteration_reachable_numbers)
            .map(|n| *n)
            .collect();
    }

    println!("Part 1: {:?}", reachable_numbers.iter().sum::<i32>());

    let mut reachable_numbers = HashSet::<i32>::new();
    reachable_numbers.insert(0);
    loop {
        let mut current_iteration_reachable_numbers = HashSet::<i32>::new();
        for reachable_number in &reachable_numbers {
            for button in &buttons {
                let new_display_value = press_button(*reachable_number, button);
                if new_display_value >= 10_000 {
                    continue;
                }
                current_iteration_reachable_numbers
                    .insert(new_display_value);
            }
        }

        let diff = current_iteration_reachable_numbers.difference(&reachable_numbers).collect::<Vec<&i32>>();
        if diff.len() == 0 {
            break;
        }

        reachable_numbers = reachable_numbers
            .union(&current_iteration_reachable_numbers)
            .map(|n| *n)
            .collect();
    }

    println!("Part 2: {:?}", reachable_numbers.iter().sum::<i32>())
}

fn press_button(display_value: i32, button: &str) -> i32 {
    if button == "" {
        return display_value;
    }

    if button == "oct" {
        let display_value_oct = format!("{display_value:o}");
        return display_value_oct.parse().unwrap();
    }

    if button == "bksp" {
        return display_value / 10;
    }

    if button.starts_with("*") {
        return display_value * button[1..].parse::<i32>().unwrap();
    }

    if button.contains("->") {
        let display_value_str = display_value.to_string();
        return display_value_str
            .replace(
                button.chars().nth(0).unwrap(),
                &button.chars().nth_back(0).unwrap().to_string(),
            )
            .parse()
            .unwrap();
    }

    if button.starts_with("/") {
        return display_value / button[1..].parse::<i32>().unwrap();
    }

    if button.len() == 1 {
        let display_value_str = display_value.to_string();
        return (display_value_str + button).parse().unwrap();
    }

    panic!("Unknown button type: {:?}", button);
}

fn parse_instructions(input: &str) -> Vec<&str> {
    let lines: Vec<&str> = input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();

    lines[0]
        .trim_prefix("[")
        .trim_suffix("]")
        .split("] [")
        .collect()
}
