// Task 2 asks for the FURTHEST possible distance!

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
const N: usize = COLORS.len();

/// Return the index of a color in the pattern
fn position(color: char) -> usize {
    COLORS.iter().position(|&c| c == color).unwrap()
}

/// For a given color, return the colors we want next in descending order of priority
fn wanted(color: char) -> Vec<char> {
    let begin = position(color) as usize;
    COLORS
        .iter()
        .rev()
        .cycle()
        .skip(N - 1 - begin) // for y, skip (6 - 1 - 2) = 3, so to y, next would be o
        .take(N)
        .copied()
        .collect()
}

/// Calculate the cost of a single step, from current to wanted
/// Taking wrap-around and same-color into account
fn step(current: char, next: char) -> u32 {
    let current = position(current) as u32;
    let next = position(next) as u32;

    if next > current {
        next - current
    } else {
        next + N as u32 - current
    }
}

/// Calculate the total cost when executing the given input
fn total_cost(input: &str) -> u32 {
    input
        .chars()
        .scan('r', |current, next| {
            let cost = step(*current, next);
            *current = next;
            Some(cost)
        })
        .sum()
}

#[derive(Debug)]
struct Optimizer {
    /// The remaining colors we can place
    remaining: [u32; N],

    /// The current color the cursor points at
    current_position: char,
}

impl Optimizer {
    /// Crate Optimizer
    /// Fill remaining + available from the input colors
    fn from_str(input: &str) -> Optimizer {
        let mut remaining: [u32; N] = [0,0,0,0,0,0];

        for c in input.chars() {
            remaining[position(c)] += 1;
        }

        Optimizer {
            remaining,
            current_position: COLORS[0],
        }
    }
    
    /// Total number of colors still available
    fn available(&self) -> u32 {
        self.remaining.iter().sum()
    }

    /// Do the needful
    fn optimize(mut self) -> String {
        let mut result = String::with_capacity(self.available() as usize);

        while self.available() > 0 {
            let candidates = wanted(self.current_position);

            for c in candidates {
                if self.remaining[position(c)] > 0 {
                    result.push(c);
                    self.remaining[position(c)] -= 1;
                    self.current_position = c;
                    break;
                }
            }
        }

        result
    }
}

fn main() {
    let input = include_str!("../input.txt");
    let optimizer = Optimizer::from_str(input);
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

#[test]
fn test_optimizer_empty() {
    let o = Optimizer::from_str("");
    let result = o.optimize();
    assert_eq!(result, "");
}

#[test]
fn test_optimizer_simple() {
    let o = Optimizer::from_str("roygbvroygbv");
    let result = o.optimize();
    assert_eq!(result, "rrvvbbggyyoo");
}

#[test]
fn test_optimizer_gaps() {
    let o = Optimizer::from_str("robvrobvrobvrobvrobv");
    let result = o.optimize();
    assert_eq!(result, "rrrrrvvvvvbbbbbooooo");
}
