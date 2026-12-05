use std::fs;

fn main() {
    let input = fs::read_to_string("day4/input.txt").unwrap();
    let barcodes = parse_instructions(&input);

    let mut total_instructions = 0;
    for barcode in barcodes {
        for substr_index in 1..=barcode.len() {
            let mut instruction = vec![' '; substr_index];
            instruction.clone_from_slice(&barcode[0..substr_index]);

            if check_match(&mut instruction, &barcode) {
                total_instructions += substr_index;
                break;
            }
        }
    }

    println!("Part 1: {:?}", total_instructions);

    let barcodes = parse_instructions(&input);
    let giant_barcode: Vec<char> = barcodes.into_iter().flatten().collect();

    let mut total_instructions = 0;
    for substr_index in 1..=giant_barcode.len() {
        let mut instruction = vec![' '; substr_index];
        instruction.clone_from_slice(&giant_barcode[0..substr_index]);

        if check_match(&mut instruction, &giant_barcode) {
            total_instructions += substr_index;
            break;
        }
    }

    println!("Part 2: {:?}", total_instructions);
}

fn check_match(instruction: &mut [char], barcode: &[char]) -> bool {
    for section in barcode.chunks(instruction.len()) {
        for char_index in 0..section.len() {
            let inst_char = instruction[char_index];
            let sect_char = section[char_index];

            if inst_char == sect_char {
                continue;
            }

            if inst_char == '?' && sect_char != '?' {
                instruction[char_index] = sect_char;
                continue;
            }

            if inst_char != '?' && sect_char == '?' {
                continue;
            }

            return false;
        }
    }

    return true;
}

fn parse_instructions(input: &str) -> Vec<Vec<char>> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.chars().collect())
        .collect()
}
