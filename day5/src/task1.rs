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
    if a == 0 {
        return b;
    }
    let mut tmp = n; // 1232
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

fn apply_button(acc: u32, button: &Button) -> u32 {
    let new_acc: u32 = match *button {
        Button::Number(n) => (10 * acc) + n,
        Button::Replace(a, b) => replace(a, b, acc),
        Button::Multiply(n) => acc * n,
        Button::Back => acc / 10,
        Button::Divide(n) => acc / n,
        Button::Oct => oct(acc),
    };

    if new_acc > 9999 { acc } else { new_acc }
}

struct Node {
    acc: u32,
    depth: u32,
}

fn main() {
    let input = include_str!("../input.txt");
    let buttons = parse_input(input);

    let mut done: HashSet<u32> = HashSet::new();
    let mut todo: Vec<Node> = Vec::new();
    todo.push(Node {
        acc: 0,
        depth: 0,
    });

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

    println!("Result = {}", done.iter().sum::<u32>());
}