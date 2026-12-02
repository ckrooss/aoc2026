use std::collections::HashMap;
use anyhow::Result;
const INPUT: &str = include_str!("../input.txt");

enum SortBy {
    Biggest,
    Smallest,
}


fn get(sortby: SortBy, n: usize) -> Result<u32> {
    let mut counts: HashMap<u32, u32> = HashMap::new();
    for number in INPUT.lines().map(|l| l.parse::<u32>().expect("must be parseable")) {
        *counts.entry(number).or_insert(0) += 1;
    }
    let mut counts_vec: Vec<(u32, u32)> = counts.into_iter().collect();
    match sortby {
        SortBy::Biggest => {counts_vec.sort_by_key(|f| f.1)},
        SortBy::Smallest => {counts_vec.sort_by_key(|f| std::cmp::Reverse(f.1))}
    }
    
    Ok(counts_vec.iter().rev().take(n).map(|f|f.0).product())
}

fn main() {
    match get(SortBy::Biggest, 3) {
        Ok(result) => println!("biggest 3: {}", result),
        Err(e) => println!("Error: {}", e),
    }

    match get(SortBy::Smallest, 3) {
        Ok(result) => println!("smallest 3: {}", result),
        Err(e) => println!("Error: {}", e),
    }

    let mut v: Vec<u32> = vec![1,2,3,5];
    for f in v.iter_mut().filter(|&&mut f|f > 0) {
        println!("Got {}", f);
    }

    for f in v.iter().cloned().filter(|&f|f > 0) {
        println!("Got {}", f);
    }

    for f in v.into_iter().filter(|&f|f > 0) {
        println!("Got {}", f);
    }
}

