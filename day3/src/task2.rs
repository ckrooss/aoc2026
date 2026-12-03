/**
 * The Elves hand you a map of all of the trees in the area (your puzzle input).
 * The map is a grid where each position either contains a tree (#) or just ground (.).
 * Your job is to count the number of times that four trees occur exactly at the four corners of a grid-aligned square.
 * As you're finishing your analysis, one of the Elves points out that the local afforestation protocols
 * don't actually require that the trees be planted in a grid-aligned way. The resulting squares might be rotated!
 * Your job is once again to count squares, but now, you'll need to include squares at any rotation
 * Analyze your map again. Allowing for rotated squares, how many squares does the map contain?
 */
struct Forest {
    width: usize,
    trees: Vec<bool>,
}

impl Forest {
    #[cfg(test)]
    fn new(width: usize) -> Self {
        Forest {
            width,
            trees: vec![false; width * width],
        }
    }

    fn from_str(input: &str) -> Self {
        let mut width = 0;
        let mut trees = Vec::new();

        // Assume a square forest and panic on mismatches
        for (y, line) in input.lines().enumerate() {
            if width == 0 {
                width = line.len();
                assert_ne!(width, 0, "Line cannot be empty");
                trees.resize(width * width, false);
            } else {
                assert_eq!(width, line.len(), "Lines must have consistent width");
            }

            for (x, c) in line.chars().enumerate() {
                if c == '#' {
                    trees[x + (width * y)] = true;
                }
            }
        }

        Forest { width, trees }
    }

    /// Returns true if the requested coordinates holds a tree
    fn tree(&self, x: usize, y: usize) -> bool {
        if x >= self.width || y >= self.width {
            return false;
        }
        self.trees[x + (self.width * y)]
    }

    #[cfg(test)]
    /// Returns a mutable reference to a tree for test purposes
    fn tree_mut(&mut self, x: usize, y: usize) -> &mut bool {
        &mut self.trees[x + (self.width * y)]
    }
}

/// Return the total number of squares in a forest, given by an input string
fn count_squares(input: &str) -> u32 {
    let forest = Forest::from_str(input);
    let mut squares: u32 = 0;

    for x in 0..forest.width {
        for y in 0..forest.width {
            // Only search for squares when the starting point is a tree
            if !forest.tree(x, y) {
                continue;
            }

            // We search for squares with distances from 1 to N-1, e.g. a 3x3 forest can contain
            // a square with a distance of 2 from the starting point
            for distance in 1..forest.width {
                // Filter out points that are below the forest
                // We cannot do this for x because rotation moves points back left
                if y + distance >= forest.width {
                    break;
                }

                // Search for rotated squares. Rotation is given in integer units, where the corner
                // of the top-right point moves down one for each step. All other points follow from this
                for rotation in 0..distance {
                    if check_square(&forest, x, y, distance, rotation) {
                        squares += 1;
                    }
                }
            }
        }
    }

    squares
}

fn main() {
    let input = include_str!("../input.txt");
    let squares = count_squares(input);
    println!("total squares = {squares}");
}

/// Return true if the specified coordinates hold a tree, given the specified
/// distance (e.g. square width) and rotation parameters
fn check_square(forest: &Forest, x: usize, y: usize, distance: usize, rotation: usize) -> bool {
    // check bottom-left corner too far left and top right corner too far right.
    // bottom-right corner too far down is already handled outside
    if rotation > x || x + distance - rotation >= forest.width {
        return false;
    }

    forest.tree(x + distance - rotation, y + rotation) // top-right
        && forest.tree(x - rotation, y + distance - rotation) // bottom-left
        && forest.tree(x + distance - (2 * rotation), y + distance) // bottom-right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_square_no_rotate() {
        let mut forest = Forest::new(5);
        *forest.tree_mut(0, 0) = true;
        *forest.tree_mut(4, 0) = true;
        *forest.tree_mut(0, 4) = true;
        *forest.tree_mut(4, 4) = true;
        assert!(check_square(&forest, 0, 0, 4, 0));
    }

    #[test]
    fn check_square_4_rotate_1() {
        let mut forest = Forest::new(5);
        /*
          01234
        0 .#...
        1 ....#
        2 .....
        3 #....
        4 ...#.
        */

        *forest.tree_mut(1, 0) = true;
        *forest.tree_mut(4, 1) = true;
        *forest.tree_mut(0, 3) = true;
        *forest.tree_mut(3, 4) = true;

        assert!(check_square(&forest, 1, 0, 4, 1));
    }

    #[test]
    fn check_square_6_rotate_2() {
        let mut forest = Forest::new(7);
        /*
          0123456
        0 ..#....
        1 .......
        2 ......#
        3 .......
        4 #......
        5 .......
        6 ....#..
        */

        *forest.tree_mut(2, 0) = true;
        *forest.tree_mut(6, 2) = true;
        *forest.tree_mut(4, 6) = true;
        *forest.tree_mut(0, 4) = true;

        assert!(check_square(&forest, 2, 0, 6, 2));
    }

    // The following examples are directly from the task description
    #[test]
    fn count_squares_one() {
        assert_eq!(count_squares("#...#\n.....\n.....\n.....\n#...#"), 1);
        assert_eq!(count_squares(".#...\n....#\n.....\n#....\n...#."), 1);
        assert_eq!(count_squares("..#..\n.....\n#...#\n.....\n..#.."), 1);
        assert_eq!(
            count_squares("....#..\n.......\n#......\n.......\n......#\n.......\n..#...."),
            1
        );
    }

    #[test]
    fn count_squares_five() {
        assert_eq!(count_squares("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 5);
    }

    #[test]
    fn count_squares_six() {
        assert_eq!(
            count_squares("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#"),
            6
        );
        assert_eq!(
            count_squares("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#.."),
            6
        );
    }

    #[test]
    fn count_squares_full() {
        assert_eq!(
            count_squares("#######\n#######\n#######\n#######\n#######\n#######\n#######"),
            196
        );
    }

    #[test]
    fn forest_build() {
        let f = Forest::from_str("#######\n#######\n#######\n#######\n#######\n#######\n#######");
        assert_eq!(f.width, 7);
        assert!(f.tree(0, 0));
        assert!(!f.tree(999, 999));
    }
}
