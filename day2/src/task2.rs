use std::collections::HashMap;

// repeat once for all possible offsets
const PATTERN: &str = "roygbvroygbv";

fn position(color: char) -> u32 {
    PATTERN.find(color).unwrap() as u32
}

fn wanted(color: char) -> Vec<char> {
    let begin = position(color) as usize;
    let pattern = &PATTERN[begin + 1..begin + 7];

    pattern.chars().rev().collect()
}

fn step(current: char, wanted: char) -> u32 {
    let cost: i32 = position(wanted) as i32 - position(current) as i32;
    if cost <= 0 {
        // Wrap around
        (cost + 6) as u32
    } else {
        // Easy case
        cost as u32
    }
}

fn total_cost(input: &str) -> u32 {
    let mut total_cost: u32 = 0;
    let mut current_position = 'r';

    for c in input.chars() {
        total_cost += step(current_position, c);
        current_position = c;
    }

    total_cost
}

#[derive(Debug)]
struct Optimizer {
    remaining: HashMap<char, u32>,
    available: u32,
    current_position: char,
}

impl Optimizer {
    fn new() -> Optimizer {
        Optimizer {
            remaining: HashMap::new(),
            available: 0,
            current_position: 'r',
        }
    }

    fn parse(&mut self, input: &str) {
        for c in input.chars() {
            *self.remaining.entry(c).or_insert(0) += 1;
            self.available += 1;
        }
    }

    fn optimize(mut self) -> String {
        let mut result = String::with_capacity(self.available as usize);

        while self.available > 0 {
            let candidates = wanted(self.current_position);

            for candidate in candidates {
                if *self.remaining.entry(candidate).or_insert(0) > 0 {
                    result.push(candidate);
                    self.remaining.entry(candidate).and_modify(|f| *f -= 1);
                    self.available -= 1;
                    self.current_position = candidate;
                    break;
                }
            }
        }

        result
    }
}

fn main() {
    let input = include_str!("../input.txt");
    let mut optimizer = Optimizer::new();
    optimizer.parse(input);
    println!("Optimizer: {:?}", optimizer);
    let optimized = optimizer.optimize();
    println!("optimized: {:}", optimized);
    let total_cost_before = total_cost(input);
    println!("Total cost before {}", total_cost_before);
    let total_cost_after = total_cost(&optimized);
    println!("Total cost after {}", total_cost_after);
}

#[test]
fn test_position() {
    assert_eq!(position('r'), 0);
    assert_eq!(position('o'), 1);
    assert_eq!(position('y'), 2);
    assert_eq!(position('g'), 3);
    assert_eq!(position('b'), 4);
    assert_eq!(position('v'), 5);
}

#[test]
fn test_step() {
    assert_eq!(step('r', 'r'), 6);
    assert_eq!(step('r', 'o'), 1);
    assert_eq!(step('r', 'v'), 5);

    assert_eq!(step('b', 'v'), 1);
    assert_eq!(step('b', 'r'), 2);
    assert_eq!(step('b', 'b'), 6);
}

#[test]
fn test_wanted() {
    // roygbv
    assert_eq!(wanted('r'), vec!['r', 'v', 'b', 'g', 'y', 'o']);
    assert_eq!(wanted('g'), vec!['g', 'y', 'o', 'r', 'v', 'b']);
    assert_eq!(wanted('v'), vec!['v', 'b', 'g', 'y', 'o', 'r']);
}

#[test]
fn test_total_cost() {
    assert_eq!(total_cost("roygbv"), 11);
    assert_eq!(total_cost("vbgyor"), 30);
    assert_eq!(total_cost("vvvvvv"), 35);
}
