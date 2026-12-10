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

fn weight_mat(mat : HashMap::<u32, HashSet<u32>>) -> HashMap<u32, f32>{
    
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

fn part_1(string : &str) -> u32 {
    let mat = get_adjency_mat(string);
    let wmat = weight_mat(mat);
    *wmat.iter().max_by(|(_,v), (_, v2)| v.total_cmp(v2)).unwrap().0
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
}