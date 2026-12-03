const N: usize = 141;

fn main() {
    let input = include_str!("../input.txt");
    let mut forest = [[false; N]; N];


    for (y, line) in input.lines().enumerate() {
        if y >= N {
            break;
        }
        for (x, c) in line.chars().enumerate() {
            if x >= N {
            break;
        }
            if c == '#' {
                forest[x][y] = true;
            }
        }
    }

    let mut squares: u32 = 0;

    for x in 0..N {
        for y in 0..N {
            if forest[x][y] == false {
                continue;
            }

            let max_step = N-std::cmp::max(x,y);
            for distance in 1..max_step {
                if forest[x][y+distance] == false {
                    continue;
                }
                if forest[x+distance][y+distance] == false {
                    continue;
                }
                if forest[x+distance][y] == false {
                    continue;
                }
                squares += 1;
            }
        }
    }

    println!("Total squares: {}", squares);
}
