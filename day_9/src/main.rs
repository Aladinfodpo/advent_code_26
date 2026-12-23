use std::collections::HashMap;
use std::collections::HashSet;
use std::env;
use std::fs;
use std::hash::Hash;
use std::vec;

fn get_file() -> String {
    let exe_path = env::current_exe().expect("Failed to get exe path");
    let filename = exe_path.parent().unwrap().join("input.txt");
    fs::read_to_string(filename).expect("File is missing")
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum ConnectionType {
    Vertical,
    Horizontal,
    F,
    J,
    L,
    T7, 
    Block,
    Unknown
}

impl ConnectionType {
    fn weight(connection : &ConnectionType) -> usize {
        match connection {
            ConnectionType::Vertical => 2,
            ConnectionType::Horizontal => 3,
            ConnectionType::F => 5,
            ConnectionType::J => 13,
            ConnectionType::L => 11,
            ConnectionType::T7 => 7,
            ConnectionType::Block => 0,
            ConnectionType::Unknown => 0,
        }
    }

    fn get_touching(&self, (i,j) : (usize, usize)) -> [(usize, usize); 2]{
        match self {
            ConnectionType::Vertical => [(i-1, j), (i+1, j)],
            ConnectionType::Horizontal => [(i, j-1), (i, j+1)],
            ConnectionType::F => [(i+1, j), (i, j+1)],
            ConnectionType::J => [(i-1, j), (i, j-1)],
            ConnectionType::L => [(i, j+1), (i-1, j)],
            ConnectionType::T7 => [(i+1, j), (i, j-1)],
            _ => panic!("not possible ?"),
        }
    }

    fn get_next(&self,(i0, j0) : (&mut usize, &mut usize), (i,j) : (usize, usize), ) -> (usize, usize){
        let possible = self.get_touching((i, j));

        let index = possible.iter().position(|&(ci, cj)| ci != *i0 || cj != *j0).expect("internal error : can't comme from there");
        (*i0, *j0) = (i, j);
        possible[index]
    }

    fn from_char(c : char) -> Self {
        match c {
            '#' => ConnectionType::Block,
            '-' => ConnectionType::Horizontal,
            '|' => ConnectionType::Vertical,
            'F' => ConnectionType::F,
            'J' => ConnectionType::J,
            'L' => ConnectionType::L,
            '7' => ConnectionType::T7,
            '.' => ConnectionType::Unknown,
            o => panic!("char not registered {}", o)
        }
    }


    fn from_free_dir(direction : &Direction, direction2 : &Direction) -> Self{
        match (direction, direction2) {
            (Direction::North, Direction::East) => Self::L,
            (Direction::North, Direction::South) => Self::Vertical,
            (Direction::North, Direction::West) => Self::J,
            (Direction::East, Direction::South) => Self::F,
            (Direction::East, Direction::West) => Self::Horizontal,
            (Direction::South, Direction::West) => Self::T7,
            _ => panic!("should not have happen")
        }
    }

    fn is_touching_from(self : &Self, direction : Direction) -> Option<bool> {
        match self {
            ConnectionType::Vertical => Some(direction == Direction::North || direction == Direction::South),
            ConnectionType::Horizontal => Some(direction == Direction::West || direction == Direction::East),
            ConnectionType::F => Some(direction == Direction::East || direction == Direction::South),
            ConnectionType::J => Some(direction == Direction::North || direction == Direction::West),
            ConnectionType::L => Some(direction == Direction::North || direction == Direction::East),
            ConnectionType::T7 => Some(direction == Direction::West || direction == Direction::South),
            ConnectionType::Block => Some(false),
            ConnectionType::Unknown => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction{
    North,
    East,
    South,
    West
}
const DELTAS: [Direction; 4] = [Direction::North, Direction::East, Direction::South, Direction::West];

impl Direction {
    fn get_coord(self : &Self) -> (isize, isize){
        match self {
            Direction::North => (-1, 0),
            Direction::East => (0, 1),
            Direction::South => (1, 0),
            Direction::West => (0, -1),
        }
    }

    fn inverse(self : &Self) -> Self{
        match self {
            Direction::North => Direction::South,
            Direction::East => Direction::West,
            Direction::South => Direction::North,
            Direction::West => Direction::East,
        }
    }
}

fn main() {
    println!("Part 1 : {}", part_1(&get_file()));
    println!("Part 2 : {}", part_2(&get_file()));
}

fn read_map(string: &str) -> Vec<Vec<ConnectionType>>{
    string.lines().map(
        |line| {
            line.chars().map(ConnectionType::from_char
            ).collect()
        }
    ).collect()
}

fn get_connected_neighbours(
    map : &Vec<Vec<ConnectionType>>,
    (i, j) : (usize, usize)) -> Vec<(Direction, bool)>{
    DELTAS.iter().filter_map(|direction|{
        let (di, dj) = Direction::get_coord(direction);
        if let (Some(ni), Some(nj)) = (i.checked_add_signed(di), j.checked_add_signed(dj)) {
          if let Some(connection) = map.get(ni).and_then(|line| line.get(nj)){
            return match connection.is_touching_from(direction.inverse()) {
                Some(true) => Some((*direction, true)),
                Some(false) => None,
                None => Some((*direction, false)),
            }
          }
        }
        None
    }).collect()
}

fn change_connection(map : &Vec<Vec<ConnectionType>>, (i, j) : (usize, usize)) -> Result<Option<ConnectionType>, u8>{
    let needy_dir = get_connected_neighbours(map, (i, j));
    
    if needy_dir.len() < 2 {
       Err(needy_dir.len() as u8) 
    }else{
        if needy_dir.len() == 2 {
            Ok(Some(ConnectionType::from_free_dir(&needy_dir[0].0, &needy_dir[1].0)))
        }else{
            let without_unknown = needy_dir.iter().filter(|(_, sure)| *sure).collect::<Vec<_>>();
            if without_unknown.len() == 2 {
               Ok(Some(ConnectionType::from_free_dir(&without_unknown[0].0, &without_unknown[1].0)))
            }else {
                if without_unknown.len() > 2 {
                    Err(needy_dir.len() as u8) 
                }else {
                    Ok(None)
                }
            }
        }
    }
}

fn solve(map : &Vec<Vec<ConnectionType>>) -> Vec<Vec<ConnectionType>>{
    let mut map = map.clone();
    let mut has_changed = true;
    while has_changed{
        has_changed = false;
        let mut new_map = map.clone();
        new_map.iter_mut().enumerate().for_each( |(i, line)|{
            line.iter_mut().enumerate().for_each( |(j, connection)|{
                if *connection == ConnectionType::Unknown  {
                    match change_connection(&map, (i, j)).expect("Error"){
                        Some(new_connection) => {has_changed = true; *connection = new_connection;},
                        None => (),
                    }
                }
            })
        });
        map = new_map;
    }

    map
}

fn get_touching_unknown(map : &Vec<Vec<ConnectionType>>, (i,j) : (usize, usize), touching : &mut HashSet::<(usize, usize)>){
    if touching.insert((i,j)){
        for new_pos in DELTAS.iter().filter_map(|direction|{
            let (di, dj) = Direction::get_coord(direction);
            if let (Some(ni), Some(nj)) = (i.checked_add_signed(di), j.checked_add_signed(dj)) {
            if let Some(connection) = map.get(ni).and_then(|line| line.get(nj)){
                return match connection {
                    ConnectionType::Unknown => Some((ni, nj)),
                    _ => None,
                }
            }
            }
            None
        }){
            get_touching_unknown(map, new_pos, touching);
        }
    }
}

fn get_connexe_merdouille(map : &Vec<Vec<ConnectionType>>) -> Vec<HashSet<(usize, usize)>>{
    let mut visited = HashSet::<(usize, usize)>::new();
    let mut clusters : Vec<HashSet<(usize, usize)>> = Vec::new();
    for (i, line) in map.iter().enumerate() {
        for (j, connection) in line.iter().enumerate(){
            if *connection == ConnectionType::Unknown {
                if !visited.contains(&(i,j)){
                    let mut merdouille = HashSet::new();
                     get_touching_unknown(map, (i,j), &mut merdouille);
                    clusters.push(merdouille);
                    visited.extend(clusters.last().unwrap());
                }
            }
        }
    }
    clusters
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
struct IdEdge{
    e1 : (usize, usize),
    e2 : (usize, usize),
}

impl Hash for IdEdge{
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        let d1 = self.e1.0 * 200 + self.e1.1;
        let d2 = self.e2.0 * 200 + self.e2.1;
        d1.max(d2).hash(state);
        d1.min(d1).hash(state);
    }
}

fn follow_untill_unknown(map : &Vec<Vec<ConnectionType>>, (i0, j0) : (usize, usize), (i, j) : (usize, usize),) -> (usize, usize){
    let (mut i1, mut j1) = (i0,j0);
    let (mut i, mut j) = (i,j);

    while map[i][j] != ConnectionType::Unknown{
        (i, j) = map[i][j].get_next((&mut i1, &mut j1), (i,j));
        if i == i0 && j == j0 {
            panic!("not found");
        }
    }

    (i, j)
}

fn get_graph_edges(map : &Vec<Vec<ConnectionType>>, nodes : &Vec<HashSet<(usize, usize)>>) -> Vec<HashMap<IdEdge, usize>>{
    let mut edges = vec![HashMap::new(); nodes.len()];
    for (i_first, node) in nodes.iter().enumerate(){
        for (i,j) in node {
            for (direction, sure) in get_connected_neighbours(map, (*i, *j)){
                if sure {
                    let (di, dj) = direction.get_coord();
                    let (ni, nj) = (i.checked_add_signed(di).unwrap(), j.checked_add_signed(dj).unwrap());
                    let unknown_pos = follow_untill_unknown(map, (*i, *j), (ni, nj));

                    let i_second = nodes.iter().position(|node| node.contains(&unknown_pos)).unwrap();
                    edges.get_mut(i_first).unwrap().insert(IdEdge{e1 : (*i, *j), e2: unknown_pos}, i_second);
                    edges.get_mut(i_second).unwrap().insert(IdEdge{e1 : (*i, *j), e2: unknown_pos}, i_first);
                }
            }
        }
    }
    edges
}
 
fn count_time(map : &Vec<Vec<ConnectionType>>) -> usize {
    map.iter().enumerate().map(
        |(i,line)|
         line.iter().enumerate().map(
            |(j, c)|
             (i+j*1000+1)*ConnectionType::weight(c)
            ).sum::<usize>()
    ).sum()
}

fn part_1(string: &str) -> usize{
    let map = read_map(string);
    let map = solve(&map);
    count_time(&map)
}

fn part_2(string: &str) -> usize{
    let map = read_map(string);
    let mut map = solve(&map);
    solve_full(&mut map);
    count_time(&map)
} 

fn solve_full(map : &mut Vec<Vec<ConnectionType>>){
    let mut had_changes = true;
    while had_changes {
        let nodes = get_connexe_merdouille(&map);
        let edges = get_graph_edges(&map, &nodes);
        had_changes = solve_with_linked(map, &edges, &nodes);
    }
}

fn change_connection_with_linked(map : &Vec<Vec<ConnectionType>>, (i, j) : (usize, usize), edges : &HashMap<IdEdge, usize>, inode : usize) -> Result<Option<ConnectionType>, u8>{
    let binding = get_connected_neighbours(map, (i, j));
    let needy_dir = binding.iter().filter(|(direction, unknown)| {
        if !*unknown{
            let (di, dj) = direction.get_coord();
            let (ni, nj) = (i.checked_add_signed(di).unwrap(), j.checked_add_signed(dj).unwrap());
            match edges.get(&IdEdge{e1 : (i,j), e2 : (ni, nj)}) {
                Some(i) => *i != inode,
                None => true,
            }
        }else{
            true
        }
    }).collect::<Vec<_>>();
    
    if needy_dir.len() < 2 {
       Err(needy_dir.len() as u8) 
    }else{
        if needy_dir.len() == 2 {
            Ok(Some(ConnectionType::from_free_dir(&needy_dir[0].0, &needy_dir[1].0)))
        }else{
            let without_unknown = needy_dir.iter().filter(|(_, sure)| *sure).collect::<Vec<_>>();
            if without_unknown.len() == 2 {
               Ok(Some(ConnectionType::from_free_dir(&without_unknown[0].0, &without_unknown[1].0)))
            }else {
                if without_unknown.len() > 2 {
                    Err(needy_dir.len() as u8) 
                }else {
                    Ok(None)
                }
            }
        }
    }
}

fn solve_with_linked(map : &mut Vec<Vec<ConnectionType>>, edges : &Vec<HashMap<IdEdge, usize>>, nodes : &Vec<HashSet<(usize, usize)>>) -> bool{
    let mut had_changes = false;
    for (inode, node) in nodes.iter().enumerate(){
        let mut has_changed = true;
        while has_changed{
            has_changed = false;
            for (i, j) in node{
                if map[*i][*j] == ConnectionType::Unknown  {
                    match change_connection_with_linked(&map, (*i, *j), &edges[inode], inode).expect("Error"){
                        Some(new_connection) => {has_changed = true; had_changes = true; map[*i][*j] = new_connection;},
                        None => (),
                    }
                }
            }      
        }
    }
    had_changes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count(){
        assert_eq!(part_1("F-7\n|#|\nL-J"), 50104);
    }

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(concat!(
            "..........\n",
            ".|.F..|...\n",
            "..|....-..\n",
            "...L.F-..J\n",
            "L...#...-.\n",
            ".....-...|\n",
            "..7#L..|..\n",
            "|.........\n",
            "..||..-.-.\n",
            ".........."
        )), 1853455);
    }

     #[test]
    fn test_solve() {
        assert_eq!(solve(&read_map(
            concat!(
            "..........\n",
            ".|.F..|...\n",
            "..|....-..\n",
            "...L.F-..J\n",
            "L...#...-.\n",
            ".....-...|\n",
            "..7#L..|..\n",
            "|.........\n",
            "..||..-.-.\n",
            ".........."
            )
        )), 
        read_map(concat!(
            "F7F-.....7\n",
            "|||F..|L..\n",
            "..||FJL-..\n",
            "...LJF-..J\n",
            "L..7#L..-7\n",
            "F..JF-.F7|\n",
            "|F7#L..|||\n",
            "|||F...JLJ\n",
            "||||..---7\n",
            "LJLJL----J"
        ))
    );
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(concat!(
            "..........\n",
            ".|.F..|...\n",
            "..|....-..\n",
            "...L.F-..J\n",
            "L...#...-.\n",
            ".....-...|\n",
            "..7#L..|..\n",
            "|.........\n",
            "..||..-.-.\n",
            ".........."
        )), 2663193);
    }

     #[test]
    fn test_solve_full() {
        let mut mat = solve(&read_map(
            concat!(
            "..........\n",
            ".|.F..|...\n",
            "..|....-..\n",
            "...L.F-..J\n",
            "L...#...-.\n",
            ".....-...|\n",
            "..7#L..|..\n",
            "|.........\n",
            "..||..-.-.\n",
            ".........."
            )
        ));
        solve_full(&mut mat);
        assert_eq!(mat, 
        read_map(concat!(
            "F7F-7F7F-7\n",
            "|||FJ||L7|\n",
            "||||FJL-J|\n",
            "|LJLJF---J\n",
            "L--7#L---7\n",
            "F--JF-7F7|\n",
            "|F7#L7||||\n",
            "|||F7|LJLJ\n",
            "|||||L---7\n",
            "LJLJL----J"
        ))
    );
    }
}