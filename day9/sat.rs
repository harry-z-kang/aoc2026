use varisat::{ExtendFormula, Lit, Solver, solver::SolverError};

use super::DIRECTION_DELTAS;

struct Edge {
    cells: [usize; 2],
    literal: Lit,
}

impl Edge {
    fn other_cell(&self, cell: usize) -> usize {
        if self.cells[0] == cell {
            self.cells[1]
        } else {
            self.cells[0]
        }
    }
}

// Bits follow DIRECTION_DELTAS: down, right, up, left.
fn ports(tile: char) -> Option<u8> {
    match tile {
        '|' => Some(0b0101),
        '-' => Some(0b1010),
        'F' => Some(0b0011),
        '7' => Some(0b1001),
        'L' => Some(0b0110),
        'J' => Some(0b1100),
        _ => None,
    }
}

fn tile_for_ports(mask: u8) -> char {
    match mask {
        0b0101 => '|',
        0b1010 => '-',
        0b0011 => 'F',
        0b1001 => '7',
        0b0110 => 'L',
        0b1100 => 'J',
        _ => unreachable!("A solved cell must have exactly two connections"),
    }
}

fn exactly_two(solver: &mut Solver<'_>, literals: &[Lit]) {
    if literals.len() < 2 {
        solver.add_clause(&[]);
        return;
    }

    // At least two: excluding any one variable must leave a true variable.
    for excluded in 0..literals.len() {
        let clause = literals
            .iter()
            .enumerate()
            .filter_map(|(index, &literal)| (index != excluded).then_some(literal))
            .collect::<Vec<_>>();
        solver.add_clause(&clause);
    }

    // At most two: no triple of connections can all be present.
    for i in 0..literals.len() {
        for j in i + 1..literals.len() {
            for k in j + 1..literals.len() {
                solver.add_clause(&[!literals[i], !literals[j], !literals[k]]);
            }
        }
    }
}

fn connected_components(
    active: &[bool],
    cell_edges: &[[Option<usize>; 4]],
    edges: &[Edge],
    selected: &[bool],
) -> (usize, Vec<usize>) {
    let mut components = vec![usize::MAX; active.len()];
    let mut count = 0;
    let mut stack = Vec::new();

    for start in 0..active.len() {
        if !active[start] || components[start] != usize::MAX {
            continue;
        }

        components[start] = count;
        stack.push(start);
        while let Some(cell) = stack.pop() {
            for &edge_index in cell_edges[cell].iter().flatten() {
                if !selected[edge_index] {
                    continue;
                }
                let neighbor = edges[edge_index].other_cell(cell);
                if components[neighbor] == usize::MAX {
                    components[neighbor] = count;
                    stack.push(neighbor);
                }
            }
        }
        count += 1;
    }

    (count, components)
}

/// Fill the unknown cells with one loop through every non-wall cell.
/// An unsatisfiable map is returned unchanged.
pub(super) fn find_single_loop(map: &mut [Vec<char>]) -> Result<bool, SolverError> {
    let rows = map.len();
    if rows == 0 || map[0].is_empty() {
        return Ok(false);
    }
    let cols = map[0].len();
    if map.iter().any(|row| row.len() != cols) {
        return Ok(false);
    }

    let active = map
        .iter()
        .flatten()
        .map(|&tile| tile != '#')
        .collect::<Vec<_>>();
    if !active.iter().any(|&cell| cell) {
        return Ok(false);
    }

    let mut solver = Solver::new();
    let mut edges = Vec::new();
    let mut cell_edges = vec![[None; 4]; rows * cols];

    // Create each undirected edge once. Adjacent cells share its variable.
    for row in 0..rows {
        for col in 0..cols {
            let cell = row * cols + col;
            if !active[cell] {
                continue;
            }
            for (direction, &(dr, dc)) in DIRECTION_DELTAS.iter().enumerate().take(2) {
                let neighbor_row = row + dr as usize;
                let neighbor_col = col + dc as usize;
                if neighbor_row >= rows || neighbor_col >= cols {
                    continue;
                }
                let neighbor = neighbor_row * cols + neighbor_col;
                if !active[neighbor] {
                    continue;
                }

                let index = edges.len();
                edges.push(Edge {
                    cells: [cell, neighbor],
                    literal: solver.new_lit(),
                });
                cell_edges[cell][direction] = Some(index);
                cell_edges[neighbor][(direction + 2) % 4] = Some(index);
            }
        }
    }

    for row in 0..rows {
        for col in 0..cols {
            let cell = row * cols + col;
            if !active[cell] {
                continue;
            }
            let incident = cell_edges[cell]
                .iter()
                .flatten()
                .map(|&index| edges[index].literal)
                .collect::<Vec<_>>();
            exactly_two(&mut solver, &incident);

            let tile = map[row][col];
            if tile == '.' {
                continue;
            }
            let Some(required) = ports(tile) else {
                return Ok(false);
            };
            for direction in 0..4 {
                let connected = required & (1 << direction) != 0;
                match cell_edges[cell][direction] {
                    Some(index) => {
                        let literal = edges[index].literal;
                        solver.add_clause(&[if connected { literal } else { !literal }]);
                    }
                    None if connected => return Ok(false),
                    None => {}
                }
            }
        }
    }

    while solver.solve()? {
        // There is one SAT variable per edge and no auxiliary variables.
        let mut selected = vec![false; edges.len()];
        for literal in solver.model().expect("A satisfiable formula has a model") {
            selected[literal.index()] = literal.is_positive();
        }
        let (count, components) = connected_components(&active, &cell_edges, &edges, &selected);

        // A connected graph in which every vertex has degree two is one cycle.
        if count == 1 {
            for row in 0..rows {
                for col in 0..cols {
                    let cell = row * cols + col;
                    if !active[cell] {
                        continue;
                    }
                    let mut mask = 0;
                    for direction in 0..4 {
                        if cell_edges[cell][direction].is_some_and(|index| selected[index]) {
                            mask |= 1 << direction;
                        }
                    }
                    map[row][col] = tile_for_ports(mask);
                }
            }
            return Ok(true);
        }

        // Every disconnected region must connect to the rest of the grid.
        // These cuts reject all closed loops on that region, not just the
        // particular arrangement found in this model. An empty cut is unsat.
        let mut cuts = vec![Vec::new(); count];
        for edge in &edges {
            let first = components[edge.cells[0]];
            let second = components[edge.cells[1]];
            if first != second {
                cuts[first].push(edge.literal);
                cuts[second].push(edge.literal);
            }
        }
        for cut in cuts {
            solver.add_clause(&cut);
        }
    }

    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(rows: &[&str]) -> Vec<Vec<char>> {
        rows.iter().map(|row| row.chars().collect()).collect()
    }

    fn assert_solution(original: &[Vec<char>], solved: &[Vec<char>]) {
        let rows = solved.len();
        let cols = solved[0].len();
        let mut start = None;
        let mut required = 0;
        for row in 0..rows {
            for col in 0..cols {
                if original[row][col] == '#' {
                    assert_eq!(solved[row][col], '#');
                    continue;
                }
                required += 1;
                start = Some((row, col));
                if original[row][col] != '.' {
                    assert_eq!(solved[row][col], original[row][col]);
                }
                let mask = ports(solved[row][col]).expect("Every usable tile must be filled");
                for (direction, &(dr, dc)) in DIRECTION_DELTAS.iter().enumerate() {
                    if mask & (1 << direction) == 0 {
                        continue;
                    }
                    let next_row = row as i32 + dr;
                    let next_col = col as i32 + dc;
                    assert!((0..rows as i32).contains(&next_row));
                    assert!((0..cols as i32).contains(&next_col));
                    let neighbor = ports(solved[next_row as usize][next_col as usize]).unwrap();
                    assert_ne!(neighbor & (1 << ((direction + 2) % 4)), 0);
                }
            }
        }

        let mut seen = vec![false; rows * cols];
        let mut stack = vec![start.unwrap()];
        let mut reached = 0;
        while let Some((row, col)) = stack.pop() {
            if seen[row * cols + col] {
                continue;
            }
            seen[row * cols + col] = true;
            reached += 1;
            let mask = ports(solved[row][col]).unwrap();
            for (direction, &(dr, dc)) in DIRECTION_DELTAS.iter().enumerate() {
                if mask & (1 << direction) != 0 {
                    stack.push(((row as i32 + dr) as usize, (col as i32 + dc) as usize));
                }
            }
        }
        assert_eq!(
            reached, required,
            "The result must be a single connected loop"
        );
    }

    #[test]
    fn exactly_two_accepts_only_assignments_with_two_connections() {
        for count in 0..=4 {
            for assignment in 0usize..1 << count {
                let mut solver = Solver::new();
                let literals = (0..count).map(|_| solver.new_lit()).collect::<Vec<_>>();
                exactly_two(&mut solver, &literals);
                for (index, &literal) in literals.iter().enumerate() {
                    solver.add_clause(&[if assignment & (1 << index) != 0 {
                        literal
                    } else {
                        !literal
                    }]);
                }
                assert_eq!(solver.solve().unwrap(), assignment.count_ones() == 2);
            }
        }
    }

    #[test]
    fn fills_a_loop_and_preserves_clues_and_walls() {
        let original = grid(&["F.7", ".#.", "L.J"]);
        let mut solved = original.clone();
        assert!(find_single_loop(&mut solved).unwrap());
        assert_eq!(solved, grid(&["F-7", "|#|", "L-J"]));
        assert_solution(&original, &solved);
    }

    #[test]
    fn handles_a_rectangular_grid() {
        let original = grid(&["...", "..."]);
        let mut solved = original.clone();
        assert!(find_single_loop(&mut solved).unwrap());
        assert_solution(&original, &solved);
    }

    #[test]
    fn rejects_disconnected_fixed_loops_even_when_they_are_adjacent() {
        for original in [grid(&["F7F7", "LJLJ"]), grid(&["F7#F7", "LJ#LJ"])] {
            let mut solved = original.clone();
            assert!(!find_single_loop(&mut solved).unwrap());
            assert_eq!(solved, original);
        }
    }

    #[test]
    fn rejects_impossible_clues_without_mutating_the_map() {
        let original = grid(&["F7", "FJ"]);
        let mut solved = original.clone();
        assert!(!find_single_loop(&mut solved).unwrap());
        assert_eq!(solved, original);
    }

    fn brute_force_loop(map: &[Vec<char>]) -> bool {
        let mut neighbors = vec![Vec::new(); 9];
        let mut all = 0u16;
        for row in 0..3 {
            for col in 0..3 {
                if map[row][col] == '#' {
                    continue;
                }
                let cell = row * 3 + col;
                all |= 1 << cell;
                for (dr, dc) in DIRECTION_DELTAS {
                    let nr = row as i32 + dr;
                    let nc = col as i32 + dc;
                    if (0..3).contains(&nr)
                        && (0..3).contains(&nc)
                        && map[nr as usize][nc as usize] != '#'
                    {
                        neighbors[cell].push(nr as usize * 3 + nc as usize);
                    }
                }
            }
        }
        if all.count_ones() < 4 {
            return false;
        }

        fn visit(cell: usize, start: usize, seen: u16, all: u16, neighbors: &[Vec<usize>]) -> bool {
            if seen == all {
                return neighbors[cell].contains(&start);
            }
            neighbors[cell].iter().any(|&next| {
                seen & (1 << next) == 0 && visit(next, start, seen | (1 << next), all, neighbors)
            })
        }
        let start = all.trailing_zeros() as usize;
        visit(start, start, 1 << start, all, &neighbors)
    }

    #[test]
    fn matches_brute_force_for_every_three_by_three_wall_layout() {
        for walls in 0..512 {
            let mut original = vec![vec!['.'; 3]; 3];
            for cell in 0..9 {
                if walls & (1 << cell) != 0 {
                    original[cell / 3][cell % 3] = '#';
                }
            }
            let expected = brute_force_loop(&original);
            let mut solved = original.clone();
            assert_eq!(
                find_single_loop(&mut solved).unwrap(),
                expected,
                "Wall layout {walls}"
            );
            if expected {
                assert_solution(&original, &solved);
            } else {
                assert_eq!(solved, original);
            }
        }
    }
}
