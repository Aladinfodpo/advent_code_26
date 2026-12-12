use std::collections::HashMap;
use std::env;
use std::fs;
use std::hash::Hash;

fn get_file() -> String {
    let exe_path = env::current_exe().expect("Failed to get exe path");
    let filename = exe_path.parent().unwrap().join("input.txt");
    fs::read_to_string(filename).expect("File is missing")
}

fn main() {
    println!("Part 1 : {:?}", part_1(&get_file()));
}

#[derive(Clone, Debug, Hash)]
enum PointIs{
    At(i32, i32),
    From(i32, i32, String),
    Between(String, String),
}

fn parse_line(string : &str) -> (String, PointIs){
    let words : Vec<&str> = string.split(' ').collect();
    match words[2] {
        "at" => {
            let coords = words[3].split(',').collect::<Vec<_>>();
            (words[0].to_string(), PointIs::At(coords[0].parse().unwrap(), coords[1].parse().unwrap()))
        },
        "between" => {(words[0].to_string(), PointIs::Between(words[3].to_string(), words[5].to_string()))},
        _ => {
            if words[3] == "from"{
                let coords = words[2].split(',').collect::<Vec<_>>();
                (words[0].to_string(), PointIs::From(coords[0].parse().unwrap(), coords[1].parse().unwrap(), words[4].to_string()))
            }else{
                panic!("not expected");
            }
        }
    }
    
}


fn resolve(instructions : &HashMap<String, PointIs>, id : String, resolved : &mut HashMap<String, (i32, i32)>) -> (i32, i32){
    match resolved.get(&id) {
        Some((x, y)) => (*x, *y),
        None => {
            let (x, y) = match instructions.get(&id).unwrap() {
                PointIs::At(x, y) => (*x, *y),
                PointIs::From(x, y, other) => {
                    let (i, j) = resolve(instructions, other.clone(), resolved);
                    (i+x, j+y)
                },
                PointIs::Between(other1, other2) => {
                    let (x1, y1) = resolve(instructions, other1.clone(), resolved);
                    let (x2, y2) = resolve(instructions, other2.clone(), resolved);
                    ((x1+x2)/2, (y1+y2)/2)
                },
            };
            resolved.insert(id, (x, y));
            (x, y)
        },
    }
}

fn part_1(string : &str) -> (i32,i32){
    let instructions : HashMap<String, PointIs> = string.lines().map(|line| {parse_line(line)}).collect();
    let mut resolved = HashMap::<String, (i32, i32)>::new();
    resolve(&instructions, "SHOVEL".to_string(), &mut resolved)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_range() {
        assert_eq!(
            part_1(concat!(
                "A is at 10606,13707\n",
                "B is +17,-161 from A\n",
                "C is -91,+60 from D\n",
                "E is at 10379,13888\n",
                "G is +0,-0 from H\n",
                "SHOVEL is between F and C\n",
                "F is at 9960,13817\n",
                "D is between E and B\n",
            ))

            , (10185, 13797));
    }
}