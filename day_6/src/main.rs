use std::collections::HashMap;
use std::collections::HashSet;
use std::env;
use std::fs;

fn get_file() -> String {
    let exe_path = env::current_exe().expect("Failed to get exe path");
    let filename = exe_path.parent().unwrap().join("input.txt");
    fs::read_to_string(filename).expect("File is missing")
}

fn main() {
    println!("Part 1 : {}", part_1(&get_file()));
    println!("Part 2 : {:?}", part_2(&get_file(), [(47, 30), (29, 59), (56, 35)], 2026));
}

fn get_adjency_mat(string : &str) -> HashMap::<u32, HashSet<u32>>{
    let mut res = HashMap::<u32, HashSet<u32>>::new();

    for line in string.lines(){
        let first_rest : Vec<_> = line.split('-').collect();
        let others = first_rest[1].split(',').map(|c| c.parse().unwrap()).collect::<Vec<u32>>();
        let first= first_rest[0].parse().unwrap();
        
        res.entry(first).and_modify(|v| others.iter().for_each(|x| {v.insert(*x);} )).or_insert(HashSet::from_iter(others.iter().cloned()));
        for other in others{
            res.entry(other).and_modify(|v| {v.insert(first);}).or_insert(HashSet::from([first]));
        }
    }
    res
}

fn weight_mat(mat : &HashMap::<u32, HashSet<u32>>) -> HashMap<u32, f32>{
    
    let n = mat.iter().len();
    let mut element_to_update = mat.iter().filter(|(_, queue)| queue.len() == 1).map(|(h,_)| {*h}).collect::<HashSet<_>>();
    let mut connection_req = 1;
    let mut res = HashMap::new();

    while res.iter().len() < n{
        if element_to_update.is_empty(){
            element_to_update = mat.iter().filter(|(_, queue)| queue.iter().filter(|x| !res.contains_key(*x)).count() == 2).map(|(h,_)| {*h}).collect::<HashSet<_>>();
            connection_req = 2;
        }

        let mut next_element = HashSet::new();
        for element in element_to_update.iter(){
            if !res.contains_key(element){
                let set = mat.get(element).unwrap();
                let (ressed, to_do): (Vec<u32>, Vec<u32>) = set.iter().partition(|x| res.contains_key(*x));

                if to_do.len() <= connection_req {
                    res.insert(*element, ressed.iter().fold(1.0f32, |acc, x| acc + res.get(x).unwrap()));
                    next_element.extend(to_do);
                }
            }
        }
        element_to_update.clear();
        element_to_update = next_element;
        connection_req = 1;
    }
    res
}

fn get_center(mat : &HashMap::<u32, HashSet<u32>>) -> u32{
    let wmat = weight_mat(mat);
    *wmat.iter().max_by(|(_,v), (_, v2)| v.total_cmp(v2)).unwrap().0
}

fn part_1(string : &str) -> u32 {
    get_center(&get_adjency_mat(string))
}

const HALF_MAP_SIZE : usize = 100usize;
struct Map {
    pub placed : HashMap::<u32, (i32, i32)>,
    pub map_200 : [[u32; HALF_MAP_SIZE * 2]; HALF_MAP_SIZE * 2],
}

impl Map {
    fn new() -> Self{
        Map { placed: HashMap::new(), map_200: [[0u32; HALF_MAP_SIZE*2]; HALF_MAP_SIZE*2]}
    }

    fn place(&mut self, x : u32, i : i32, j : i32){
        if !self.is_free(i, j){
            panic!("error replacing node");
        }
        self.map_200[(i + HALF_MAP_SIZE as i32) as usize][(j + HALF_MAP_SIZE as i32) as usize] = x;
        self.placed.insert(x, (i,j));
    }

    fn is_free(&self, i : i32, j : i32) -> bool {
        self.map_200[(i + HALF_MAP_SIZE as i32) as usize][(j + HALF_MAP_SIZE as i32) as usize] == 0
    }
}

fn find_square(mat : &HashMap::<u32, HashSet<u32>>, map : &Map, x : u32, v_placed : &HashSet<u32>) -> Option<[u32; 4]>{
    for p0 in v_placed{
        for p2 in mat.get(&x).unwrap() {
            if p2 != p0 {
                let p2_voisin = mat.get(p2).unwrap();
                for p3 in p2_voisin{
                    if map.placed.contains_key(p3) {
                        let p3_voisin = mat.get(p3).unwrap();
                        if p3_voisin.contains(p0){
                            return Some([*p0, x, *p2, *p3]);
                        }
                    }
                }
            }
        }
    }
    None
}

fn unfold(mat : &HashMap::<u32, HashSet<u32>>) -> HashMap::<u32, (i32, i32)>{
    let center = get_center(mat);
    let mut map = Map::new();
    map.place(center, 0, 0);

    let mut to_place: HashSet<u32> =
    {
        let voisinage = mat.get(&center).unwrap();
        let mut it_voisin_center = voisinage.iter();
        let up = *it_voisin_center.next().unwrap();
        map.place(up, 0, 1);
        it_voisin_center.copied().collect()
    };
    
    while !to_place.is_empty(){
        let mut next_iter_to_place = HashSet::new();
        for element in to_place.iter(){
            if !map.placed.contains_key(element) {
                let voisins = mat.get(element).unwrap();
                let (v_placed, v_todo) : (HashSet<u32>, HashSet<u32>) = voisins.iter().partition(|x| map.placed.contains_key(*x));

                if let Some(square) = find_square(mat, &map, *element, &v_placed){
                    let p0_coord = map.placed.get(&square[0]).unwrap().clone();
                    let p3_coord = map.placed.get(&square[3]).unwrap().clone();
                    if map.placed.contains_key(&square[2]){
                        let p2_coord = map.placed.get(&square[2]).unwrap().clone();
                        map.place(square[1], p2_coord.0 + p0_coord.0 - p3_coord.0,p2_coord.1 + p0_coord.1 - p3_coord.1);
                    }else {
                        let (mut diff_i, mut diff_j) = (p3_coord.0 - p0_coord.0, p3_coord.1 - p0_coord.1); 
                        if !map.is_free(p0_coord.0 + diff_j, p0_coord.1 + diff_i){
                            (diff_i, diff_j) = (-diff_i, -diff_j);
                        };
                        map.place(square[1], p0_coord.0 + diff_j, p0_coord.1 + diff_i);
                        map.place(square[2], p3_coord.0 + diff_j, p3_coord.1 + diff_i);

                        next_iter_to_place.extend(mat.get(&square[2]).unwrap());
                    }
                    next_iter_to_place.extend(v_todo);
                }
            }
        }
        to_place.clear();
        to_place = next_iter_to_place;
    }
    if map.placed.len() < mat.len(){
        panic!("ERROR");
    }
    map.placed
}

fn part_2(string : &str, p123 : [(i32, i32); 3], id : u32) -> (i32, i32) {
    let mat = get_adjency_mat(string);
    let placing = unfold(&mat);
    let mut p1_coord = placing.get(&1).unwrap().clone();

    let p1_diff = (p123[0].0 - p1_coord.0, p123[0].1 - p1_coord.1);

    let mut p2_coord = placing.get(&2).unwrap().clone();
    let mut p3_coord = placing.get(&3).unwrap().clone();
    let mut pid_coord = placing.get(&id).unwrap().clone();

    p1_coord = p123[0].clone();
    p2_coord = (p2_coord.0 + p1_diff.0 - p1_coord.0, p2_coord.1 + p1_diff.1- p1_coord.1);
    p3_coord = (p3_coord.0 + p1_diff.0 - p1_coord.0, p3_coord.1 + p1_diff.1- p1_coord.1);
    pid_coord = (pid_coord.0 + p1_diff.0 - p1_coord.0, pid_coord.1 + p1_diff.1- p1_coord.1);

    let matrixes = [
        ( 1, 0, 0, 1),
        (-1, 0, 0, 1),
        ( 1, 0, 0,-1),
        (-1, 0, 0,-1),
        ( 0, 1, 1, 0),
        ( 0,-1, 1, 0),
        ( 0, 1,-1, 0),
        ( 0,-1,-1, 0)
    ];

    for matrix in matrixes{
        let p2_turned = (matrix.0 * p2_coord.0 + matrix.1 * p2_coord.1 + p1_coord.0, matrix.2 * p2_coord.0 + matrix.3 * p2_coord.1 + p1_coord.1);
        let p3_turned = (matrix.0 * p3_coord.0 + matrix.1 * p3_coord.1 + p1_coord.0, matrix.2 * p3_coord.0 + matrix.3 * p3_coord.1 + p1_coord.1);
        if p2_turned == p123[1] && p3_turned == p123[2] {
            return (matrix.0 * pid_coord.0 + matrix.1 * pid_coord.1 + p1_coord.0, matrix.2 * pid_coord.0 + matrix.3 * pid_coord.1 + p1_coord.1);
        }
    } 

    panic!("not found ???");
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        assert_eq!(
            part_1(concat!(
                "7-8\n",
                "6-9,8\n",
                "1-4,6\n",
                "5-7,6,2\n",
                "9-2,4\n",
                "3-1\n",
                "8-3\n"
            )
        ), 6);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(
            part_2(concat!(
                "7-8\n",
                "6-9,8\n",
                "1-4,6\n",
                "5-7,6,2\n",
                "9-2,4\n",
                "3-1\n",
                "8-3\n"
            ), 
            [(11, 20), (10, 22), (12, 20)],
            7
        ), (12, 22));
    }

    #[test]
    fn test_part_2_2() {
        assert_eq!(
            part_2(concat!(
                "7-8\n",
                "6-9,8\n",
                "1-4,6\n",
                "5-7,6,2\n",
                "9-2,4\n",
                "3-1\n",
                "10-4,11\n",
                "11-9,10\n",
                "8-3\n"
            ), 
            [(11, 20), (10, 22), (12, 20)],
            7
        ), (12, 22));
    }
}