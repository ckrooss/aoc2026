#[derive(Debug, PartialEq)]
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

fn calculate_result(buttons: Vec<Button>) -> u32 {
    let mut acc: u32 = 0;
    for button in buttons {
        match button {
            Button::Number(n) => {
                if acc == 0 {
                    acc = n
                } else {
                    acc *= 10;
                    acc += n;
                }
            }
            Button::Replace(a, b) => acc = replace(a, b, acc),
            Button::Multiply(n) => acc *= n,
            Button::Back => acc /= 10,
            Button::Divide(n) => acc /= n,
            Button::Oct => {acc = oct(acc)}
        }
    }

    acc
}

fn main() {
    let input = include_str!("../input.txt");
    let buttons = parse_input(input);
    let result = calculate_result(buttons);
    println!("Result = {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn calculate_result_examples() {
        assert_eq!(calculate_result(parse_input("")), 0);
        assert_eq!(calculate_result(parse_input("[9] [oct] [bksp]")), 1);
        assert_eq!(calculate_result(parse_input("[9] [/2] [/2]")), 2);
        assert_eq!(calculate_result(parse_input("[9] [/2]")), 4);
        assert_eq!(calculate_result(parse_input("[9] [oct] [/2]")), 5);
        assert_eq!(calculate_result(parse_input("[9] [*9] [bksp]")), 8);
        assert_eq!(calculate_result(parse_input("[9]")), 9);
        assert_eq!(calculate_result(parse_input("[9] [oct]")), 11);
        assert_eq!(calculate_result(parse_input("[9] [oct] [oct]")), 13);
        assert_eq!(calculate_result(parse_input("[9] [/2] [*9]")), 36);
        assert_eq!(calculate_result(parse_input("[9] [*9] [/2]")), 40);
        assert_eq!(calculate_result(parse_input("[9] [9] [/2]")), 49);
        assert_eq!(calculate_result(parse_input("[9] [*9]")), 81);
        assert_eq!(calculate_result(parse_input("[9] [*9] [1->9]")), 89);
        assert_eq!(calculate_result(parse_input("[9] [9]")), 99);
        assert_eq!(calculate_result(parse_input("[9] [oct] [9]")), 119);
        assert_eq!(calculate_result(parse_input("[9] [*9] [oct]")), 121);
        assert_eq!(calculate_result(parse_input("[9] [9] [oct]")), 143);
        assert_eq!(calculate_result(parse_input("[9] [*9] [*9]")), 729);
        assert_eq!(calculate_result(parse_input("[9] [*9] [9]")), 819);
        assert_eq!(calculate_result(parse_input("[9] [9] [*9]")), 891);
        assert_eq!(calculate_result(parse_input("[9] [9] [9]")), 999);
    }

    #[test]
    fn replace_examples() {
        assert_eq!(replace(3, 4, 12345), 12445);
        assert_eq!(replace(1, 2, 987654321), 987654322);
        assert_eq!(replace(8, 2, 828282828), 222222222);
    }

        #[test]
    fn octal_examples() {
        assert_eq!(oct(0), 0);
        assert_eq!(oct(123), 173);
        assert_eq!(oct(999), 1747);
    }
}
