use std::collections::HashMap;

fn parse_input(input: &str) -> HashMap<u32, Vec<u32>> {
    let mut grid: HashMap<u32, Vec<u32>> = HashMap::new();

    for line in input.lines() {
        if let Some((from, to_list)) = line.split_once('-') {
            let from = from.parse::<u32>().unwrap();

            for to in to_list.split(',') {
                let to = to.parse::<u32>().unwrap();
                grid.entry(from).or_default().push(to);
                grid.entry(to).or_default().push(from);
            }
        }
    }

    grid
}

fn task1() {
    let input = include_str!("../input.txt");
    let mut grid = parse_input(input);
    println!("Grid len: {}", grid.len());

   while grid.len() > 1 {
        let to_remove: Vec<u32> = grid
            .iter()
            .filter_map(|(k, v)| {
                if v.len() != 4 || !v.iter().all(|k| grid.contains_key(k)) {
                    Some(k)
                } else {
                    None
                }
            })
            .copied()
            .collect();

        for item in to_remove {
            grid.remove(&item);
        }
    }
    println!("Middle: {:?}", grid);
}

#[derive(Clone, Debug)]
struct Light {
    id: u32,
    connections: Vec<u32>
}

struct Grid {
    grid: Vec<Option<Light>>,
    width: usize,
}

impl Grid {
    fn new() -> Self {
        let width = 100;

       Grid {
        grid: vec![None; width * width],
        width
       } 
    }

    fn insert(&mut self, x: usize, y: usize, light: Light) {
        assert!(x < self.width);
        assert!(y < self.width);
        self.grid[x + self.width * y] = Some(light);
    }

    fn get<'a>(&'a self, x: usize, y: usize) -> Option<&'a Light>{
        assert!(x < self.width);
        assert!(y < self.width);
        self.grid.get(x + self.width * y).and_then(|cell| cell.as_ref())
    }

    fn get_mut<'a>(&'a mut self, x: usize, y: usize) -> Option<&'a mut Light>{
        assert!(x < self.width);
        assert!(y < self.width);
        self.grid.get_mut(x + self.width * y).and_then(|cell| cell.as_mut())
    }
}


fn task2() {
    let input = include_str!("../input.txt");
    let mut input = parse_input(input);
    let mut grid = Grid::new();

    grid.insert(47, 30, Light{id: 1, connections: input.remove(&1u32).unwrap()});
    grid.insert(29, 59, Light{id: 2, connections: input.remove(&2u32).unwrap()});
    grid.insert(56, 35, Light{id: 3, connections: input.remove(&3u32).unwrap()});
    
    let todo: Vec<&Light> = vec![grid.get(47, 30).unwrap(), grid.get(29, 59).unwrap(), grid.get(56, 35).unwrap()];
}

fn main() {
    task1();
    task2();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_insert() {
        let mut grid = Grid::new();
        let light = Light{id: 4, connections: vec![5, 6]};
        grid.insert(1, 1, light);
        assert_eq!(grid.get(1, 1).unwrap().id, 4);
    }
}