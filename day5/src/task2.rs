#![feature(test)]

extern crate test;

use std::collections::HashSet;

#[derive(Debug, PartialEq, Clone)]
enum Button {
    Number(u32),
    Replace(u32, u32),
    Multiply(u32),
    Back,
    Divide(u32),
    Oct,
}

fn parse_button(input: &str) -> Option<Button> {
    if let Some(mult) = input.strip_prefix('*') {
        Some(Button::Multiply(mult.parse::<u32>().unwrap()))
    } else if let Some(mult) = input.strip_prefix('/') {
        Some(Button::Divide(mult.parse::<u32>().unwrap()))
    } else if let Some((a, b)) = input.split_once("->") {
        Some(Button::Replace(
            a.parse::<u32>().unwrap(),
            b.parse::<u32>().unwrap(),
        ))
    } else if input == "oct" {
        Some(Button::Oct)
    } else if input == "bksp" {
        Some(Button::Back)
    } else if input.len() == 1 {
        Some(Button::Number(input.parse::<u32>().unwrap()))
    } else {
        None
    }
}

fn parse_input(input: &str) -> Vec<Button> {
    input
        .split(' ')
        .filter_map(|s| s.strip_prefix('['))
        .filter_map(|s| s.strip_suffix(']'))
        .filter_map(parse_button)
        .collect()
}

fn replace(a: u32, b: u32, n: u32) -> u32 {
    if a == 0 && n == 0 {
        return b;
    }

    let mut tmp = n;
    let mut digits = 0;
    while tmp > 0 {
        tmp /= 10;
        digits += 1;
    }

    let mut result = 0;

    for idx in 0..digits {
        let mult = 10u32.pow(idx);
        let mut digit = n % (10 * mult) / mult;

        if digit == a {
            digit = b;
        }

        result += digit * mult;
    }

    result
}

fn oct(mut n: u32) -> u32 {
    let mut multiplier = 1;
    let mut result: u32 = 0;

    while n > 0 {
        result += multiplier * (n % 8);
        multiplier *= 10;
        n /= 8;
    }

    result
}

/// Apply operation of one button-press to accumulator
fn apply_button(acc: u32, button: &Button) -> u32 {
    let new_acc: u32 = match *button {
        Button::Number(n) => (10 * acc) + n,
        Button::Replace(a, b) => replace(a, b, acc),
        Button::Multiply(n) => acc * n,
        Button::Back => acc / 10,
        Button::Divide(n) => acc / n,
        Button::Oct => oct(acc),
    };

    // Results larger than 4 digits are ignored
    if new_acc > 9999 { acc } else { new_acc }
}

struct Node {
    acc: u32,
    depth: u32,
}

fn task1() {
    let input = include_str!("../input.txt");
    let buttons = parse_input(input);

    let mut todo: Vec<Node> = Vec::new();
    let mut done: HashSet<u32> = HashSet::new();

    todo.push(Node { acc: 0, depth: 0 });

    while let Some(node) = todo.pop() {
        if node.depth >= 3 {
            continue;
        }

        for button in buttons.iter() {
            let acc = apply_button(node.acc, button);
            done.insert(acc);
            todo.push(Node {
                acc,
                depth: node.depth + 1,
            });
        }
    }

    println!("Task 1 Result = {}", done.into_iter().sum::<u32>());
}

fn task2() {
    let input = include_str!("../input.txt");
    let buttons = parse_input(input);

    let mut done: HashSet<u32> = HashSet::new();
    let mut todo: Vec<Node> = Vec::new();
    todo.push(Node { acc: 0, depth: 0 });

    while let Some(node) = todo.pop() {
        for button in buttons.iter() {
            let acc = apply_button(node.acc, button);
            if done.contains(&acc) {
                continue;
            }
            done.insert(acc);
            todo.push(Node {
                acc,
                depth: node.depth + 1,
            });
        }
    }

    println!("Task 2 Result = {}", done.into_iter().sum::<u32>());
}

fn main() {
    task1();
    task2();
}

#[cfg(test)]
mod tests {
    use super::*;
    use test::Bencher;

    #[test]
    fn parse_input_examples() {
        assert_eq!(parse_input("[4]"), [Button::Number(4)]);
        assert_eq!(parse_input("[6->9]"), [Button::Replace(6, 9)]);
        assert_eq!(parse_input("[*4]"), [Button::Multiply(4)]);
        assert_eq!(parse_input("[bksp]"), [Button::Back]);
        assert_eq!(parse_input("[/9]"), [Button::Divide(9)]);
        assert_eq!(parse_input("[oct]"), [Button::Oct]);

        assert_eq!(parse_input("[4] [oct]"), [Button::Number(4), Button::Oct]);
        assert_eq!(
            parse_input("[6->9] [*4]"),
            [Button::Replace(6, 9), Button::Multiply(4)]
        );
        assert_eq!(
            parse_input("[*4] [/9]"),
            [Button::Multiply(4), Button::Divide(9)]
        );
        assert_eq!(parse_input("[bksp] [bksp]"), [Button::Back, Button::Back]);
        assert_eq!(
            parse_input("[/9] [*4]"),
            [Button::Divide(9), Button::Multiply(4)]
        );
        assert_eq!(parse_input("[oct] [/9]"), [Button::Oct, Button::Divide(9)]);
    }

    #[test]
    fn parse_button_examples() {
        assert_eq!(parse_button("4"), Some(Button::Number(4)));
        assert_eq!(parse_button("6->9"), Some(Button::Replace(6, 9)));
        assert_eq!(parse_button("*4"), Some(Button::Multiply(4)));
        assert_eq!(parse_button("bksp"), Some(Button::Back));
        assert_eq!(parse_button("/9"), Some(Button::Divide(9)));
        assert_eq!(parse_button("oct"), Some(Button::Oct));
    }

    #[test]
    fn replace_examples() {
        assert_eq!(replace(3, 4, 12345), 12445);
        assert_eq!(replace(1, 2, 987654321), 987654322);
        assert_eq!(replace(8, 2, 828282828), 222222222);
        assert_eq!(replace(0, 2, 10), 12);
        assert_eq!(replace(0, 2, 0), 2);
        assert_eq!(replace(0, 2, 10), 12);
        assert_eq!(replace(0, 2, 101), 121);
        assert_eq!(replace(0, 2, 2004), 2224);
    }

    #[test]
    fn octal_examples() {
        assert_eq!(oct(0), 0);
        assert_eq!(oct(123), 173);
        assert_eq!(oct(999), 1747);
    }

    #[cfg(test)]
    fn replace_with_strings(a: u32, b: u32, n: u32) -> u32 {
        let a = format!("{}", a);
        let b = format!("{}", b);
        let n = format!("{}", n);
        n.replace(&a, &b).parse::<u32>().unwrap()
    }

    #[cfg(test)]
    fn oct_with_strings(n: u32) -> u32 {
        format!("{:o}", n).parse::<u32>().unwrap()
    }

    #[bench]
    fn bench_replace_integers(b: &mut Bencher) {
        b.iter(|| replace(8, 2, 828282828));
    }

    #[bench]
    fn bench_replace_strings(b: &mut Bencher) {
        b.iter(|| replace_with_strings(8, 2, 828282828));
    }

    #[bench]
    fn bench_oct(b: &mut Bencher) {
        b.iter(|| oct(828828));
    }

    #[bench]
    fn bench_oct_strings(b: &mut Bencher) {
        b.iter(|| oct_with_strings(828828));
    }
}
