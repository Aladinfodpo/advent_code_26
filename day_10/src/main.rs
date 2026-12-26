use std::collections::HashSet;
use std::env;
use std::fs;

fn get_file() -> String {
    let exe_path = env::current_exe().expect("Failed to get exe path");
    let filename = exe_path.parent().unwrap().join("input.txt");
    fs::read_to_string(filename).expect("File is missing")
}

#[derive(Debug)]
enum Block {
    Path,
    Occupied,
    Shelter
}

impl Block{
    fn from_char(c : char) -> Self{
        match c {
            'S' => Block::Shelter,
            '#' => Block::Occupied,
            _ => Block::Path,
        }
    }
}

fn get_path_neighbours(
    map : &Vec<Vec<Block>>,
    (i, j) : (usize, usize)) -> Vec<(usize, usize)>{
    let deltas = [(1, 0), (-1, 0), (0, 1), (0, -1)];

    deltas.iter().filter_map(|(di, dj)|{
        if let (Some(ni), Some(nj)) = (i.checked_add_signed(*di), j.checked_add_signed(*dj)) {
          if let Some(block) = map.get(ni).and_then(|line| line.get(nj)){
            return match block{
                Block::Occupied => None,
                _ => Some((ni,nj)),
            }
          }
        }
        None
    }).collect()
}

#[derive(Debug)]
struct Region {
    map : Vec<Vec<Block>>,
    robots : Vec<(usize, usize)>
}

impl Region {
    fn get_connexe_coponent(&self) -> Vec<HashSet<(usize, usize)>>{
        self.robots.iter().map(|(ir, jr)|{
            let mut newly_added = vec![(*ir, *jr)];
            let mut linked = HashSet::from([newly_added[0]]);

            while !newly_added.is_empty(){
                let current = newly_added.pop().unwrap();
                let new_ones = get_path_neighbours(&self.map, current);
                for new_one in new_ones{
                    if linked.insert(new_one){
                        newly_added.push(new_one);
                    }
                }
            }
            linked
        }).collect()
    }
}

fn read_map(string : &str)-> Vec<Region>{
    string.split("\n\n").map(
        |region_str| {
            let lines = region_str.lines().collect::<Vec<_>>();
            let map = lines.iter().map(
                |line| { line.chars().map(Block::from_char).collect::<Vec<_>>() }
            ).collect::<Vec<_>>();
            let robots = lines.iter().enumerate().flat_map(|(i, line)|{
                line.chars().enumerate().filter_map(
                    |(j, c)| {
                        if c == '@' {Some((i,j))}else {None}
                    }
                ).collect::<Vec<_>>()
            }).collect::<Vec<_>>();
            Region { map, robots }
        }
    ).collect()
}

fn part_1(string : &str) -> u32 {
    let regions = read_map(string);
    println!("{:?}", regions.iter().map(Region::get_connexe_coponent).collect::<Vec<_>>());
    0
}

fn main() {
    println!("Checking file...");
    println!("Results: {}", part_1(&get_file()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_range() {
        assert_eq!(2, 2);
    }
}