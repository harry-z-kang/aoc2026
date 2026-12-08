use std::{
    cmp::Ordering,
    collections::{HashMap, HashSet},
    fs,
    ops::{Div, Mul, Sub},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Fraction {
    n: i64,
    d: i64,
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

fn lcm(a: i64, b: i64) -> i64 {
    a / gcd(a, b) * b
}

impl Fraction {
    const ZERO: Fraction = Fraction::from_i64(0);

    const fn from_i64(v: i64) -> Self {
        Self { n: v, d: 1 }
    }

    fn from(n: i64, d: i64) -> Fraction {
        if n == 0 {
            Fraction::ZERO
        } else {
            // reduce the fraction
            let gcd = gcd(n, d);
            let mut n = n / gcd;
            let mut d = d / gcd;
            if d < 0 {
                n = -n;
                d = -d;
            }
            Self { n, d }
        }
    }

    fn abs(&self) -> Fraction {
        Fraction::from(self.n.abs(), self.d.abs())
    }

    fn is_zero(&self) -> bool {
        self.n == 0
    }
}

impl Div for Fraction {
    type Output = Fraction;

    fn div(self, rhs: Self) -> Self::Output {
        Fraction::from(self.n * rhs.d, self.d * rhs.n)
    }
}

impl Mul for Fraction {
    type Output = Fraction;

    fn mul(self, rhs: Self) -> Self::Output {
        Fraction::from(self.n * rhs.n, self.d * rhs.d)
    }
}

impl Sub for Fraction {
    type Output = Fraction;

    fn sub(self, rhs: Self) -> Fraction {
        let lcm = lcm(self.d, rhs.d);
        let self_n = self.n * (lcm / self.d);
        let rhs_n = rhs.n * (lcm / rhs.d);
        let n = self_n - rhs_n;
        Fraction::from(n, lcm)
    }
}

impl PartialOrd for Fraction {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Fraction {
    fn cmp(&self, other: &Self) -> Ordering {
        let lcm = lcm(self.d, other.d);
        let self_n = self.n * (lcm / self.d);
        let other_n = other.n * (lcm / other.d);
        self_n.cmp(&other_n)
    }
}

/// Perform Gaussian elimination. This is based on the pseudo code from:
/// https://en.wikipedia.org/wiki/Gaussian_elimination
fn gauss(matrix: &mut [Vec<Fraction>]) {
    let mut h = 0; // pivot row
    let mut k = 0; // pivot column

    while h < matrix.len() && k < matrix[0].len() {
        // find the k-th pivot
        let i_max = matrix
            .iter()
            .enumerate()
            .skip(h)
            .max_by_key(|(_, row)| row[k].abs())
            .unwrap()
            .0;

        if matrix[i_max][k].is_zero() {
            // No pivot in this column. Pass to next column.
            k += 1;
        } else {
            // swap rows
            matrix.swap(h, i_max);

            // for all rows below pivot ...
            for i in h + 1..matrix.len() {
                let f = matrix[i][k] / matrix[h][k];

                // fill with zeros the lower part of pivot column
                matrix[i][k] = Fraction::ZERO;

                // for all remaining elements in current row ...
                for j in k + 1..matrix[0].len() {
                    matrix[i][j] = matrix[i][j] - matrix[h][j] * f;
                }
            }

            // increase pivot row and column
            h += 1;
            k += 1;
        }
    }
}

/// Perform back substitution on the given matrix after Gaussian elimination has
/// been applied.
fn back_substitution(matrix: &[Vec<Fraction>]) -> Vec<Fraction> {
    let mut vars = vec![Fraction::ZERO; matrix[0].len()];
    for row in matrix.iter().rev() {
        let i = row.iter().position(|v| !v.is_zero()).unwrap();
        let mut sum = row[row.len() - 1];
        for j in i + 1..row.len() - 1 {
            if !row[j].is_zero() {
                sum = sum - (vars[j] * row[j]);
            }
        }
        vars[i] = sum / row[i];
    }
    vars
}

fn main() {
    let input = fs::read_to_string("day7/input.txt").unwrap();
    let raw_instructions = parse_instructions(&input);

    let mut instructions = HashMap::<&str, &str>::new();
    for raw_instruction in &raw_instructions {
        let parts = raw_instruction.split(" is ").collect::<Vec<&str>>();
        instructions.insert(parts[0], parts[1]);
    }

    let result = follow_instruction("SHOVEL", &instructions);
    println!("Part 1: {},{}", result.0, result.1);

    let mut all_variables = HashSet::<&str>::new();
    for inst in &raw_instructions {
        let parts = inst.split_ascii_whitespace().collect::<Vec<&str>>();

        all_variables.insert(parts[0]);
        if parts.contains(&"between") {
            all_variables.insert(parts[3]);
            all_variables.insert(parts[5]);
        } else if parts.contains(&"from") {
            all_variables.insert(parts[4]);
        }
    }
    let mut all_variables = all_variables.into_iter().collect::<Vec<&str>>();

    // Since the equation system for variable `X` is underdetermined, make sure
    // it is the first variable and will thus be selected as pivot first. This
    // make the Gaussian elimination deterministic. The equation system is
    // determined for variable `SHOVEL`, so we don't need to move it.
    all_variables.retain(|a| *a != "X");
    all_variables.insert(0, "X");

    // save column number of each variable
    let indexes = all_variables
        .iter()
        .enumerate()
        .map(|(i, a)| (*a, i))
        .collect::<HashMap<&str, usize>>();

    // parse input again and build two matrices for the x and y variables
    let mut matrix_x = vec![vec![Fraction::ZERO; all_variables.len() + 1]; raw_instructions.len()];
    let mut matrix_y = vec![vec![Fraction::ZERO; all_variables.len() + 1]; raw_instructions.len()];

    for (i, inst) in raw_instructions.iter().enumerate() {
        let parts = inst.split_ascii_whitespace().collect::<Vec<&str>>();
        if parts.contains(&"between") {
            let i0 = indexes[parts[0]];
            let i3 = indexes[parts[3]];
            let i5 = indexes[parts[5]];

            // parts[0].x = (parts[3].x + parts[5].x) / 2
            // => parts[0].x - 1/2*parts[3].x - 1/2*parts[5].x = 0
            matrix_x[i][i0] = Fraction::from_i64(1);
            matrix_x[i][i3] = Fraction::from(-1, 2);
            matrix_x[i][i5] = Fraction::from(-1, 2);

            // parts[0].y = (parts[3].y + parts[5].y) / 2
            // => parts[0].y - 1/2*parts[3].y - 1/2*parts[5].y = 0
            matrix_y[i][i0] = Fraction::from_i64(1);
            matrix_y[i][i3] = Fraction::from(-1, 2);
            matrix_y[i][i5] = Fraction::from(-1, 2);
        } else if parts.contains(&"from") {
            let (x, y) = parts[2].split_once(',').unwrap();
            let x = x.trim_prefix("+").parse::<i64>().unwrap();
            let y = y.trim_prefix("+").parse::<i64>().unwrap();

            let i0 = indexes[parts[0]];
            let i4 = indexes[parts[4]];

            // parts[0].x = parts[4].x + x
            // => parts[0].x - parts[4].x = x
            matrix_x[i][i0] = Fraction::from_i64(1);
            matrix_x[i][i4] = Fraction::from_i64(-1);
            matrix_x[i][all_variables.len()] = Fraction::from_i64(x);

            // parts[0].y = parts[4].y + y
            // => parts[0].y - parts[4].y = y
            matrix_y[i][i0] = Fraction::from_i64(1);
            matrix_y[i][i4] = Fraction::from_i64(-1);
            matrix_y[i][all_variables.len()] = Fraction::from_i64(y);
        } else {
            let (x, y) = parts[3].split_once(',').unwrap();
            let x = x.trim_prefix("+").parse::<i64>().unwrap();
            let y = y.trim_prefix("+").parse::<i64>().unwrap();

            let i0 = indexes[parts[0]];

            matrix_x[i][i0] = Fraction::from_i64(1);
            matrix_x[i][all_variables.len()] = Fraction::from_i64(x);

            matrix_y[i][i0] = Fraction::from_i64(1);
            matrix_y[i][all_variables.len()] = Fraction::from_i64(y);
        }
    }

    gauss(&mut matrix_x);
    let vars_x = back_substitution(&matrix_x);

    gauss(&mut matrix_y);
    let vars_y = back_substitution(&matrix_y);

    println!(
        "Part 2: {},{}",
        vars_x[indexes["X"]].n, vars_y[indexes["X"]].n
    );
}

fn follow_instruction(location: &str, instructions: &HashMap<&str, &str>) -> (i32, i32) {
    let inst = instructions[location];

    if inst.contains("at") {
        let parts = inst[3..].split(",").collect::<Vec<&str>>();
        return (parts[0].parse().unwrap(), parts[1].parse().unwrap());
    }

    if inst.contains("between") {
        let parts = inst[8..].split(" and ").collect::<Vec<&str>>();

        let location0 = follow_instruction(parts[0], instructions);
        let location1 = follow_instruction(parts[1], instructions);

        return (
            (location0.0 + location1.0) / 2,
            (location0.1 + location1.1) / 2,
        );
    }

    if inst.contains("from") {
        let parts = inst.split(" from ").collect::<Vec<&str>>();
        let diff_parts = parts[0].split(",").collect::<Vec<&str>>();
        let diff: (i32, i32) = (
            diff_parts[0].parse().unwrap(),
            diff_parts[1].parse().unwrap(),
        );
        let from_location = follow_instruction(parts[1], instructions);

        return (diff.0 + from_location.0, diff.1 + from_location.1);
    }

    panic!("Unknown instruction {} at location {}", inst, location);
}

fn parse_instructions(input: &str) -> Vec<&str> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect::<Vec<&str>>()
}
