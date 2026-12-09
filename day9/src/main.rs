use crate::Tile::{ALTrace, BRTrace};

#[derive(Debug, PartialEq, Copy, Clone)]
enum Tile {
    Obstruction,
    Damage,
    VTrace,
    HTrace,
    BRTrace,
    BLTrace,
    ARTrace,
    ALTrace,
}

type Grid = Vec<Vec<Tile>>;

fn parse_input(input: &str) -> Grid {
    Vec::from_iter(input.lines().map(|line| {
        Vec::from_iter(line.chars().map(|c| match c {
            '#' => Tile::Obstruction,
            '.' => Tile::Damage,
            '|' => Tile::VTrace,
            '-' => Tile::HTrace,
            'F' => Tile::BRTrace,
            '7' => Tile::BLTrace,
            'L' => Tile::ARTrace,
            'J' => Tile::ALTrace,
            _ => panic!("Invalid char: {}", c),
        }))
    }))
}

fn deduce_tile(grid: &Grid, x: usize, y: usize) -> Option<Tile> {
    let rows = grid.len();
    let cols = grid[0].len();
    assert_eq!(rows, cols);

    // Edges
    if x == 0 && y == 0 {
        return Some(Tile::BRTrace);
    } else if x == 0 && y == cols - 1 {
        return Some(Tile::ARTrace);
    } else if x == rows - 1 && y == 0 {
        return Some(Tile::BLTrace);
    } else if x == rows - 1 && y == cols - 1 {
        return Some(Tile::ALTrace);
    }

    // Find connections
    let top_connected = if y > 0 {
        matches!(grid[x][y - 1], Tile::VTrace | Tile::BRTrace | Tile::BLTrace)
    } else {
        false
    };

    let left_connected = if x > 0 {
        matches!(grid[x - 1][y], Tile::HTrace | Tile::BRTrace | Tile::ARTrace)
    } else {
        false
    };

    let right_connected = if x < cols - 2 {
        matches!(grid[x + 1][y], Tile::HTrace | Tile::BLTrace | Tile::ALTrace)
    } else {
        false
    };

    let bottom_connected = if y < rows - 2 {
        matches!(grid[x][y + 1], Tile::VTrace | Tile::ALTrace | Tile::ARTrace)
    } else {
        false
    };

    // Find blockages
    let top_blocked = if y == 0 {
        true
    } else {
        matches!(
            grid[x][y - 1],
            Tile::HTrace | Tile::ARTrace | Tile::ALTrace | Tile::Obstruction
        )
    };

    let left_blocked = if x == 0 {
        true
    } else {
        matches!(
            grid[x - 1][y],
            Tile::VTrace | Tile::ALTrace | Tile::BLTrace | Tile::Obstruction
        )
    };

    let right_blocked = if x == rows - 1 {
        true
    } else {
        matches!(
            grid[x + 1][y],
            Tile::VTrace | Tile::ARTrace | Tile::BRTrace | Tile::Obstruction
        )
    };

    let bottom_blocked = if y == cols - 1 {
        true
    } else {
        matches!(
            grid[x][y + 1],
            Tile::HTrace | Tile::BRTrace | Tile::BLTrace | Tile::Obstruction
        )
    };

    match (top_connected, left_connected, right_connected, bottom_connected) {
        (true, true, _, _) => return Some(Tile::ALTrace),
        (true, _, true, _) => return Some(Tile::ARTrace),
        (true, _, _, true) => return Some(Tile::VTrace),
        (_, true, true, _) => return Some(Tile::HTrace),
        (_, true, _, true) => return Some(Tile::BLTrace),
        (_, _, true, true) => return Some(Tile::BRTrace),
        _ => {}
    }

    match (top_blocked, left_blocked, right_blocked, bottom_blocked) {
        (true, true, _, _) => return Some(Tile::BRTrace),
        (true, _, true, _) => return Some(Tile::BLTrace),
        (true, _, _, true) => return Some(Tile::HTrace),
        (_, true, true, _) => return Some(Tile::VTrace),
        (_, true, _, true) => return Some(Tile::ARTrace),
        (_, _, true, true) => return Some(Tile::ALTrace),
        _ => {}
    }

    None
}

/*
    Obstruction,
    Damage,
    VTrace,
    HTrace,
    BRTrace,
    BLTrace,
    ARTrace,
    ALTrace,
*/

fn deduce_grid(mut grid: Grid) -> Grid {
    let rows = grid.len();
    let cols = grid[0].len();
    assert_eq!(rows, cols);

    let mut redo = true;
    while redo {
        redo = false;
        for x in 0..cols {
            for y in 0..rows {
                if let Some(tile) = deduce_tile(&grid, x, y)
                    && tile != grid[x][y]
                {
                    grid[x][y] = tile;
                    redo = true;
                }
            }
        }
    }

    grid
}

fn main() {
    let input = include_str!("../input.txt");
    let grid = parse_input(input);
    println!("{:?}", grid);
}

#[cfg(test)]
mod tests {
    use crate::Tile::{ALTrace, HTrace};

    use super::*;

    #[test]
    fn parse_input_examples() {
        assert_eq!(
            parse_input("F-7\n|#|\nL-J"),
            vec![
                vec![Tile::BRTrace, Tile::HTrace, Tile::BLTrace],
                vec![Tile::VTrace, Tile::Obstruction, Tile::VTrace],
                vec![Tile::ARTrace, HTrace, ALTrace]
            ]
        );
    }

    #[test]
    fn deduce_examples() {
        let grid = parse_input("...#..\n......\nF...F.\nL..7..\n......\n...#..");
        let grid = deduce_grid(grid);

        let solution = parse_input("F-7#F7\nL.....\nF..JF.\nL..7..\nF.....\nL-J#LJ");
    
        println!("grid = {:?}", grid);
        println!("solution = {:?}", solution);

        for x in 0..grid[0].len() {
            for y in 0..grid.len() {
                assert_eq!(grid[x][y], solution[x][y], "Mismatch at x={x}/y={y}");
            }
        }
    }

    #[test]
    fn deduce_example_2() {
        let grid = parse_input(
            "..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n.....-...|\n..7#L..|..\n|.........\n..||..-.-.\n..........",
        );
        let grid = deduce_grid(grid);

        let solution = parse_input(
            "F7F-.....7\n|||F..|L..\n..||FJL-..\n...LJF-..J\nL..7#L..-7\nF..JF-.F7|\n|F7#L..|||\n|||F...JLJ\n||||..---7\nLJLJL----J",
        );

        for x in 0..grid[0].len() {
            for y in 0..grid.len() {
                assert_eq!(grid[x][y], solution[x][y], "Mismatch at x={x}/y={y}");
            }
        }
    }
}
