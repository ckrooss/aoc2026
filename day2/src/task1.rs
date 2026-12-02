fn position(color: char) -> u32 {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!("chars must be valid"),
    }
    
}

fn step(current: char, wanted: char) -> u32 {
    let cost: i32 = position(wanted) as i32 - position(current) as i32;
    if cost <= 0 { // Wrap around
        (cost + 6) as u32
    }
    else { // Easy case
        cost as u32
    }
} 

fn main() {
    let input = include_str!("../input.txt");
    let mut total_cost:u32 = 0;
    let mut current_position = 'r';

    for c in input.chars() {
        total_cost += step(current_position, c);
        current_position = c;
    }
    println!("Total cost {:}", total_cost);
}