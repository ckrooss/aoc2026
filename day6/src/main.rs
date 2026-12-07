use std::collections::HashMap;
use std::collections::HashSet;

const N: usize = 41;

fn parse_input(input: &str) -> HashMap<u32, HashSet<u32>> {
    let mut grid: HashMap<u32, HashSet<u32>> = HashMap::new();

    for line in input.lines() {
        if let Some((from, to_list)) = line.split_once('-') {
            let from = from.parse::<u32>().unwrap();

            for to in to_list.split(',') {
                let to = to.parse::<u32>().unwrap();
                grid.entry(from).or_default().insert(to);
                grid.entry(to).or_default().insert(from);
            }
        }
    }

    grid
}

fn find_first_corner(grid: &HashMap<u32, HashSet<u32>>) -> u32 {
    *grid
        .iter()
        .find(|item| item.1.len() == 2)
        .map(|item| item.0)
        .unwrap()
}

fn find_next_top_row_node(
    grid: &HashMap<u32, HashSet<u32>>,
    current: u32,
    top_row: &[u32],
) -> Option<u32> {
    grid[&current]
        .iter()
        .find(|n| grid[n].len() < 4 && !top_row.contains(n))
        .copied()
}

fn find_next_row(grid: &HashMap<u32, HashSet<u32>>, previous_row: Vec<u32>) {
    let mut row: Vec<u32> = Vec::new();

    let current: u32 = *grid[&previous_row[0]]
        .iter()
        .find(|n| !previous_row.contains(n))
        .unwrap();

    let right: u32 = *grid[&previous_row[previous_row.len() - 1]]
        .iter()
        .find(|n| !previous_row.contains(n))
        .unwrap();

    while current != right {
        row.push(current);
        current = curr
    }
    row.push(right);
}

fn find_rows(grid: HashMap<u32, HashSet<u32>>) -> Vec<Vec<u32>> {
    let top_left = find_first_corner(&grid);
    let mut top_row: Vec<u32> = vec![top_left];
    let mut current = top_left;
    while let Some(next) = find_next_top_row_node(&grid, current, &top_row) {
        top_row.push(next);
        current = next;

        if grid[&next].len() == 2 {
            break;
        }
    }

    let mut rows = vec![top_row.clone()];
    let mut left_col = HashSet::from([top_left]);
    let last_index = top_row.len() - 1;
    let mut row = top_row;

    for _ in 0..last_index {
        row = find_next_row(&grid, &row);
        rows.push(row);
        left_col.insert(row[0]);
    }

    vec![]
}

fn task1() {
    let input = include_str!("../input.txt");
    let mut grid = parse_input(input);
    let rows = find_rows(grid);
}

fn task2() {
    let input = include_str!("../input.txt");
    let input = parse_input(input);
}

fn main() {
    task1();
    task2();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty() {}
}
