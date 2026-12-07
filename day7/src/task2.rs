use std::collections::{BTreeSet, HashMap};

#[derive(Debug, PartialEq, Clone)]
enum Operation {
    At(i32, i32),
    Offset(i32, i32, String),
    Between(String, String),
}

fn parse_line(line: &str) -> (String, Operation) {
    let (name, rest) = line.split_once(" is ").unwrap();
    // "HRH is between SBS and TG" -> Operation::Between("SBS", "TG")
    if let Some((a, b)) = rest.split_once(" and ") {
        return (
            name.to_owned(),
            Operation::Between(a.strip_prefix("between ").unwrap().to_owned(), b.to_owned()),
        );
    }
    // "ND is +477,-17 from HJPQ" -> Operation::Offset(+477,-17, "HJPQ")
    else if let Some((offset, origin)) = rest.split_once(" from ") {
        let (x, y) = offset.split_once(',').unwrap();
        return (
            name.to_owned(),
            Operation::Offset(x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap(), origin.to_owned()),
        );
    }
    // "JTNNVJ is at 9737,11790" -> Operation::At("JTNNVJ", 9737, 11790)
    else if let Some((x, y)) = rest.split_once(",") {
        return (
            name.to_owned(),
            Operation::At(
                x.strip_prefix("at ").unwrap().parse::<i32>().unwrap(),
                y.parse::<i32>().unwrap(),
            ),
        );
    }
    panic!("Could not parse {}", line);
}

fn parse_input(input: &str) -> Vec<(String, Operation)> {
    input.lines().map(parse_line).collect()
}

fn build_indices(formulas: &Vec<(String, Operation)>) -> HashMap<String, usize> {
    let mut variables: BTreeSet<String> = BTreeSet::new();

    for (name, operation) in formulas {
        variables.insert(name.clone());

        match operation {
            Operation::Offset(_, _, origin) => {
                variables.insert(origin.clone());
            }
            Operation::Between(a, b) => {
                variables.insert(a.clone());
                variables.insert(b.clone());
            }
            _ => {}
        }
    }

    HashMap::from_iter(variables.into_iter().enumerate().map(|(idx, kv)| (kv, idx)))
}

fn diag_matrix(mut matrix: Vec<Vec<f64>>, mut results: Vec<(f64, f64)>) -> (Vec<Vec<f64>>, Vec<(f64, f64)>) {
    let ncols = matrix[0].len();
    let nrows = matrix.len();

    assert_eq!(results.len(), nrows);

    let mut rank = 0;
    for col in 0..ncols {
        // We don't have a square matrix
        if rank >= nrows {
            break;
        }
        
        // Move row to diagonal for elimation
        let mut pivot = rank;
        for row in rank+1..nrows {
            if matrix[row][col].abs() > 0.0 && matrix[row][col].abs() > matrix[pivot][col].abs() {
                pivot = row;
            }
        }

        if matrix[pivot][col] == 0.0 {
            continue;
        }

        if rank != pivot {
            matrix.swap(rank, pivot);
            results.swap(rank, pivot);
        }

        let diag_value = matrix[rank][col];

        // Normalize Row
        for item in matrix[rank].iter_mut() {
            *item /= diag_value;
        }

        // Normalize RHS
        results[rank].0 /= diag_value;
        results[rank].1 /= diag_value;

        // Eliminate entries under diagonal
        for row in rank + 1..nrows {
            let value = matrix[row][col];
            if value != 0.0 {
                matrix[row] = add_row_mult(&matrix[row], -value, &matrix[rank]);
                results[row].0 -= value * results[rank].0;
                results[row].1 -= value * results[rank].1;
            }
        }
        rank += 1;
    }

    (matrix, results)
}

fn build_matrix_and_solve(formulas: Vec<(String, Operation)>) {
    let indices = build_indices(&formulas);
    let n = indices.len();
    let mut matrix: Vec<Vec<f64>> = Vec::new();
    let mut results: Vec<(f64, f64)> = Vec::new();

    for (name, operation) in formulas {
        let mut row: Vec<f64> = vec![0.0; n];
        let var_idx: usize = indices[&name];

        match operation {
            Operation::At(x, y) => {
                row[var_idx] = 1.0;
                results.push((x as f64, y as f64));
            }
            Operation::Offset(x, y, origin) => {
                let origin_idx: usize = indices[&origin];
                row[origin_idx] = -1.0;
                row[var_idx] = 1.0;
                results.push((x as f64, y as f64));
            }
            Operation::Between(a, b) => {
                let a_idx: usize = indices[&a];
                let b_idx: usize = indices[&b];
                row[a_idx] = -1.0;
                row[b_idx] = -1.0;
                row[var_idx] = 2.0;
                results.push((0f64, 0f64));
            }
        }
        matrix.push(row);
    }

    (matrix, results) = diag_matrix(matrix, results);

    for (idx, row) in matrix.iter().enumerate() {
        if row[indices["X"]] == 1.0 {
            println!("Result for X: {:?}", results[idx]);
        }
    }
}

/// Do A = A + c*B
fn add_row_mult(a: &[f64], c: f64, b: &[f64]) -> Vec<f64> {
    a.iter().zip(b).map(|(aa, bb)| aa + (c * *bb)).collect()
}

fn main() {
    let input = include_str!("../input.txt");
    let formulas = parse_input(input);
    build_matrix_and_solve(formulas);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn add_row_mult_examples() {
        let mut a: Vec<f64> = vec![1.0, 2.0, 3.0];
        let b: Vec<f64> = vec![4.0, 5.0, 6.0];
        let c: f64 = 3.0;

        let d = add_row_mult(&a, c, &b);

        assert_eq!(d, [13.0, 17.0, 21.0]);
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

    #[test]
    fn solve_example() {
        /*
        1 1 1 | 9
        3 0 1 | 2
        0 1 0 | 4
         */
        let matrix: Vec<Vec<f64>> = vec![vec![1.0, 1.0, 1.0], vec![3.0, 0.0, 1.0], vec![0.0, 1.0, 0.0]];
        let results: Vec<(f64, f64)> = vec![(9.0, 9.0), (2.0, 2.0), (4.0, 4.0)];
        diag_matrix(matrix, results);
    }

    #[test]
    fn solve_example_2() {
        /*
         0 1 1 1 | 9
         2 3 0 1 | 2
        -4 0 1 0 | 4
         1 1 0 0 | 3
         */
        let matrix: Vec<Vec<f64>> = vec![
            vec![0.0, 1.0, 1.0, 1.0],
            vec![2.0, 3.0, 0.0, 1.0],
            vec![-4.0, 0.0, 1.0, 0.0],
            vec![1.0, 2.0, 0.0, 0.0],
        ];
        let results: Vec<(f64, f64)> = vec![(9.0, 9.0), (2.0, 2.0), (4.0, 4.0), (3.0, 3.0)];
        diag_matrix(matrix, results);
        assert!(false);
    }
}

/*
A = (4,3)
B = (C + A) / 2 -> - A + 2B - C  =  (0,0)
C = A + (1,1) -> -1A + C = (1,1)


   A  B  C   =
A  1  0  0  (4,3)
B -1  2 -1  (0,0)
C -1  0  1  (1,1)

   A  B  C  U
A  1  0  0  (4,3)
B  0  2 -1  (4,3)
C  0  0  1  (5,4)


   A  B  C  U
A  1  0  0  (4, 3)
B  0  1  0  (4.5, 3.5)
C  0  0  1  (5, 4)

 */
