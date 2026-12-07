use std::collections::HashMap;

#[derive(Debug, PartialEq, Clone)]
enum Operation {
    At(u32, u32),
    Offset(i32, i32, String),
    Between(String, String),
}

fn add_offset(offset_x: i32, offset_y: i32, origin: (u32, u32)) -> Option<(u32, u32)> {
    let (origin_x, origin_y) = origin;
    let x = (origin_x as i32).checked_add(offset_x)?;
    let y = (origin_y as i32).checked_add(offset_y)?;

    Some((x as u32, y as u32))
}

fn between(a: (u32, u32), b: (u32, u32)) -> Option<(u32, u32)> {
    let (x_a, y_a) = a;
    let (x_b, y_b) = b;

    Some(((x_a + x_b) / 2, (y_a + y_b) / 2))
}

fn calculate(operation: &Operation, positions: &HashMap<String, (u32, u32)>) -> Option<(u32, u32)> {
    match operation {
        Operation::At(x, y) => Some((*x, *y)),
        Operation::Offset(offset_x, offset_y, from) => add_offset(*offset_x, *offset_y, *positions.get(from)?),
        Operation::Between(a, b) => between(*positions.get(a)?, *positions.get(b)?),
    }
}

fn calculate_all(formulas: &HashMap<String, Operation>) -> HashMap<String, (u32, u32)> {
    let mut positions: HashMap<String, (u32, u32)> = HashMap::new();
    let mut rerun = true;

    while rerun {
        rerun = false;

        for (name, var) in formulas.iter() {
            if positions.contains_key(name) {
                //println!("Skip {} because already has value {:?}",name,positions.get(name).unwrap());
                continue;
            }

            let result = calculate(var, &positions);
            if let Some(result) = result {
                positions.insert(name.clone(), result);
                //println!("Got result {:?} for {}", result, name);
                rerun = true
            } else {
                //println!("Got no result for {}", name);
            }
        }
    }

    // Now try reversed operations
    rerun = true;
    while rerun {
        rerun = false;

        for (name, var) in formulas.iter() {
            if let Operation::Between(a, b) = var {
                let has_a = positions.contains_key(a);
                let has_b = positions.contains_key(b);
                let has_result = positions.contains_key(name);

                let new_op: Operation;
                let new_position: String;


                if has_a && has_b {
                    continue;
                } else if has_a && has_result && !has_b {
                    println!("re-checking {}, has_a={has_a}, has_b={has_b}, has_result={has_result}", name);
                    let a_pos = positions.get(a).unwrap();
                    let middle_pos = positions.get(name).unwrap();
                    
                    new_position = b.clone();
                    let x_off = (a_pos.0 as i32 - middle_pos.0 as i32).abs() / 2;
                    let y_off = (a_pos.1 as i32 - middle_pos.1 as i32).abs() / 2;
                    new_op = Operation::Offset(x_off, y_off, a.to_owned());
                } else if has_b && has_result && !has_a {
            println!("re-checking {}, has_a={has_a}, has_b={has_b}, has_result={has_result}", name);
                    let b_pos = positions.get(b).unwrap();
                    let middle_pos = positions.get(name).unwrap();
                    
                    new_position = b.clone();
                    let x_off = (b_pos.0 as i32 - middle_pos.0 as i32).abs() / 2;
                    let y_off = (b_pos.1 as i32 - middle_pos.1 as i32).abs() / 2;
                    new_op = Operation::Offset(x_off, y_off, a.to_owned());
                }
                else {
                    continue;
                }

                let result = calculate(&new_op, &positions);
                if let Some(result) = result {
                    positions.insert(new_position, result);
                    rerun = true;
                    println!("Yay, found a between -> offset solution!");
                }
            }
        }
    }

    positions
}

fn parse_line(line: &str) -> (String, Operation) {
    let (name, rest) = line.split_once(" is ").unwrap();
    // "HRH is between SBS and TG"
    if let Some((a, b)) = rest.split_once(" and ") {
        return (
            name.to_owned(),
            Operation::Between(a.strip_prefix("between ").unwrap().to_owned(), b.to_owned()),
        );
    }
    // "ND is +477,-17 from HJPQ"
    else if let Some((offset, origin)) = rest.split_once(" from ") {
        let (x, y) = offset.split_once(',').unwrap();
        return (
            name.to_owned(),
            Operation::Offset(x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap(), origin.to_owned()),
        );
    }
    // "JTNNVJ is at 9737,11790"
    else if let Some((x, y)) = rest.split_once(",") {
        return (
            name.to_owned(),
            Operation::At(
                x.strip_prefix("at ").unwrap().parse::<u32>().unwrap(),
                y.parse::<u32>().unwrap(),
            ),
        );
    }
    panic!("Could not parse {}", line);
}

fn parse_input(input: &str) -> HashMap<String, Operation> {
    let mut formulas = HashMap::from_iter(input.lines().map(parse_line));

    for (name, operation) in input.lines().map(parse_line) {
        if let Operation::Offset(offset_x, offset_y, from) = operation {
                formulas
                    .entry(from)
                    .or_insert(Operation::Offset(-offset_x, -offset_y, name));
        }
    }

    formulas
}

fn main() {
    let input = include_str!("../input.txt");
    let formulas = parse_input(input);
    let positions = calculate_all(&formulas);
    //println!("formulas({}) = {:?}", formulas.len(), formulas);
    println!("solved: {}/{}", positions.len(), formulas.len());
    println!("SHOVEL = {:?}", positions.get("SHOVEL"));
    println!("X = {:?}", positions.get("X"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn between_examples() {
        let a = (123, 456);
        let b = (121, 464);
        assert_eq!(between(a, b), Some((122, 460)));

        let a = (100, 200);
        let b = (200, 100);
        assert_eq!(between(a, b), Some((150, 150)));
    }

    #[test]
    fn offset_examples() {
        assert_eq!(add_offset(-2, 8, (123, 456)), Some((121, 464)));
        assert_eq!(add_offset(-9, -9, (111, 222)), Some((102, 213)));
        assert_eq!(add_offset(111, 222, (333, 444)), Some((444, 666)));
    }

    #[test]
    fn formula_relations() {
        let a = Operation::Offset(20, 20, "C".to_owned());
        let b = Operation::At(50, 50);
        let c = Operation::Between("B".to_owned(), "D".to_owned());
        let d = Operation::Offset(-20, -20, "B".to_owned());

        let mut formulas: HashMap<String, Operation> = HashMap::new();
        formulas.insert("A".to_owned(), a);
        formulas.insert("B".to_owned(), b);
        formulas.insert("C".to_owned(), c);
        formulas.insert("D".to_owned(), d);

        for (k, v) in formulas.iter() {
            println!("{} = {:?}", k, v);
        }

        let positions = calculate_all(&formulas);

        for (k, v) in positions.iter() {
            println!("{} = {:?}", k, v);
        }

        assert_eq!(*positions.get("A").unwrap(), (60, 60));
        assert_eq!(*positions.get("B").unwrap(), (50, 50));
        assert_eq!(*positions.get("C").unwrap(), (40, 40));
        assert_eq!(*positions.get("D").unwrap(), (30, 30));
    }

    #[test]
    fn parse_line_examples() {
        assert_eq!(
            parse_line("HRH is between SBS and TG"),
            ("HRH".to_owned(), Operation::Between("SBS".to_owned(), "TG".to_owned()))
        );
        assert_eq!(
            parse_line("KSGBFC is between RMS and JJKGFD"),
            (
                "KSGBFC".to_owned(),
                Operation::Between("RMS".to_owned(), "JJKGFD".to_owned())
            )
        );
        assert_eq!(
            parse_line("KV is between HTRV and FQWMGJ"),
            (
                "KV".to_owned(),
                Operation::Between("HTRV".to_owned(), "FQWMGJ".to_owned())
            )
        );
        assert_eq!(
            parse_line("ND is +477,-17 from HJPQ"),
            ("ND".to_owned(), Operation::Offset(477, -17, "HJPQ".to_owned()))
        );

        assert_eq!(
            parse_line("JTNNVJ is at 9737,11790"),
            ("JTNNVJ".to_owned(), Operation::At(9737, 11790))
        );

        assert_eq!(
            parse_line("HNM is at 11441,16055"),
            ("HNM".to_owned(), Operation::At(11441, 16055))
        );
    }
}
