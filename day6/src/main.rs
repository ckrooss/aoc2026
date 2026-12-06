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

fn task1() {
    let input = include_str!("../input.txt");
    let mut grid = parse_input(input);
    println!("Grid len: {}", grid.len());

    while grid.len() > 1 {
        let to_remove: Vec<u32> = grid
            .iter()
            .filter_map(|(k, v)| {
                if v.len() != 4 || !v.iter().all(|k| grid.contains_key(k)) {
                    Some(k)
                } else {
                    None
                }
            })
            .copied()
            .collect();

        for item in to_remove {
            grid.remove(&item);
        }
    }
    println!("Middle: {:?}", grid);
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
    fn empty() {
    }
}
