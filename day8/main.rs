use std::fs;

fn find_password(seed: &String, start: usize, length: usize) -> String {
    let bytes = seed.as_bytes();

    (start..start + length)
        .map(|mut pos| {
            while pos > bytes.len() {
                let offset = (pos - bytes.len() - 1) as u128;
                let step = ((8 * offset + 1).isqrt() + 1) / 2;
                let previous_len = bytes.len() as u128 + step * (step - 1) / 2;

                pos = (2 * step - (pos as u128 - previous_len)) as usize;
            }

            bytes[pos - 1] as char
        })
        .collect()
}

fn main() {
    let input = fs::read_to_string("day8/input.txt").unwrap();
    let (seed, start, length) = parse_instructions(&input);

    println!("Part 1: {}", find_password(&seed, start, length));

    println!("Part 2: {}", find_password(&seed, start + 100_000_000_000_000, length));
}

fn parse_instructions(input: &str) -> (String, usize, usize) {
    let raw_input = input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect::<Vec<_>>();

    let seed = raw_input[0].split(": ").nth(1).unwrap().to_string();
    let start = raw_input[1].split(": ").nth(1).unwrap().parse().unwrap();
    let length = raw_input[2].split(": ").nth(1).unwrap().parse().unwrap();

    return (seed, start, length);
}
