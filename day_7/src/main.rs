use std::cmp::Ordering;
use std::collections::HashMap;
use std::collections::HashSet;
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
    println!("Part 2 : {:?}", part_2(&get_file()));
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum PointIs{
    At(i32, i32),
    From(i32, i32, String),
    Between(String, String),
    AlignTo(String, String),
}

impl PointIs {
    fn create_between(s1 : String, s2 : String) -> PointIs{
        if s1.cmp(&s2) == Ordering::Greater {
            PointIs::Between(s2, s1)
        }else {
            PointIs::Between(s1, s2)
        }
    }
}

fn parse_line(string : &str) -> (String, PointIs){
    let words : Vec<&str> = string.split(' ').collect();
    match words[2] {
        "at" => {
            let coords = words[3].split(',').collect::<Vec<_>>();
            (words[0].to_string(), PointIs::At(coords[0].parse().unwrap(), coords[1].parse().unwrap()))
        },
        "between" => {(words[0].to_string(), PointIs::create_between(words[3].to_string(), words[5].to_string()))},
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

fn get_full_instructions((id , instruction) : (String, PointIs)) -> Vec<(String, PointIs)>{
    let mut instructions = vec![(id.clone(), instruction.clone())];
    match instruction {
        PointIs::At(_, _) => {},
        PointIs::From(x, y, other) => {
            instructions.push((other.clone(), PointIs::From(-x, -y, id.clone())));
        },
        PointIs::Between(p0, p1) => {
            instructions.push((p0.clone(), PointIs::AlignTo(p1.clone(), id.clone())));
            instructions.push((p1, PointIs::AlignTo(p0, id.clone())));
        },
        PointIs::AlignTo(_, _) => panic!("not possible"),
    }
    instructions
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
                PointIs::AlignTo(other1, other2) => {
                    let (x1, y1) = resolve(instructions, other1.clone(), resolved);
                    let (x2, y2) = resolve(instructions, other2.clone(), resolved);
                    ((x2-x1)+x2, (y2-y1)+y2)
                },
            };
            resolved.insert(id, (x, y));
            (x, y)
        },
    }
}

fn find_accessible_nodes(instructions : &HashMap<String, HashSet<PointIs>>) ->  HashMap<String, (i32, i32)>{
    let mut resolved = HashMap::<String, (i32, i32)>::new();
    let mut has_changed = true;

    while has_changed{
        has_changed = false;

        for (key, location) in instructions{
            if !resolved.contains_key(key){
                let res= location.iter().find_map(|path|{
                    match path {
                        PointIs::At(x, y) => Some((*x, *y)),
                        PointIs::From(x, y, other) => {
                            let (i, j) = resolved.get(other)?;
                            Some((i+x, j+y))
                        },
                        PointIs::Between(other1, other2) => {
                            let (x1, y1) = resolved.get(other1)?;
                            let (x2, y2) = resolved.get(other2)?;
                            Some(((x1+x2)/2, (y1+y2)/2))
                        },
                        PointIs::AlignTo(other1, other2) => {
                            let (x1, y1) = resolved.get(other1)?;
                            let (x2, y2) = resolved.get(other2)?;
                            Some(((x2-x1)+x2, (y2-y1)+y2))
                        },
                    }
                });
                if let Some((x,y)) = res{
                    resolved.insert(key.clone(), (x, y));
                    has_changed = true;
                }
            }
        }
    }

    resolved
}

fn part_1(string : &str) -> (i32,i32){
    let instructions : HashMap<String, PointIs> = string.lines().map(|line| {parse_line(line)}).collect();
    let mut resolved = HashMap::<String, (i32, i32)>::new();
    resolve(&instructions, "SHOVEL".to_string(), &mut resolved)
}

fn replace_id(string : &str, a : &str, b : &str) -> String{
    if string == a {b.to_string()} else {string.to_string()}
}

fn replace_instruction(instruction : &PointIs, a : &str, b : &str) -> PointIs{
    match instruction {
        PointIs::At(_, _) => instruction.clone(),
        PointIs::From(x,y, other) => PointIs::From(*x, *y, replace_id(other, a, b)),
        PointIs::Between(id1, id2) => PointIs::create_between(replace_id(id1, a, b), replace_id(id2, a, b)),
        PointIs::AlignTo(id1, id2) => PointIs::AlignTo(replace_id(id1, a, b), replace_id(id2, a, b)),
    }
}

fn replace_instructions(map : &HashMap::<String, HashSet<PointIs>>, a : &str, b : &str)-> HashMap::<String, HashSet<PointIs>>{
    let mut new_map = HashMap::<String, HashSet<PointIs>>::new();

    for (id, point) in map{
        let new_instructions : HashSet<PointIs> = point.iter().map(|instruction| replace_instruction(instruction, a, b)).collect();
        let id = replace_id(&id, a, b);

        if !new_map.contains_key(&id){
            new_map.insert(id.clone(), HashSet::<PointIs>::new());
        }
        new_map.get_mut(&id).unwrap().extend(new_instructions);
    }

    new_map
}

fn simplify(mut map : HashMap::<String, HashSet<PointIs>>) -> HashMap::<String, HashSet<PointIs>>{
    loop{
        match map.iter().find_map(|(id, instrus)| {
            for (id2, instrus2) in map.iter(){
                if id != id2 && instrus.intersection(instrus2).count() > 0{
                    return Some((id, id2));
                }
            }
            None
        }) {
            Some((a, b)) => {map = replace_instructions(&map, a, b)},
            None => {break;},
        }
    }
    map
}   

fn add_magic_instruction(map : &mut HashMap::<String, HashSet<PointIs>>){
    let mut new_instructions :Vec<(String, PointIs)> = vec![];
    for (a, instructions) in map.iter(){
        for instru_a in instructions{
            if let PointIs::Between(a1, a2) = instru_a{
                for instru_a1 in map.get(a1).unwrap(){
                    if let PointIs::From(x1,y1, b1) = instru_a1{
                        for instru_b1 in map.get(b1).unwrap(){
                            if let PointIs::AlignTo(b2, b) = instru_b1{
                                for instru_b2 in map.get(b2).unwrap(){
                                    if let PointIs::From(x2,y2, a2_bis) = instru_b2 && a2_bis == a2{
                                        new_instructions.push((a.clone(), PointIs::From((*x1-*x2)/2, (*y1-*y2)/2, b.clone())));
                                        new_instructions.push((b.clone(), PointIs::From(-(*x1-*x2)/2, -(*y1-*y2)/2, a.clone())));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    for (id, instruction) in new_instructions{
        map.get_mut(&id).unwrap().insert(instruction);
    }
}

fn visit(id : &str, map : &HashMap::<String, HashSet<PointIs>>, visited : &mut HashSet<String>) {
    if !visited.contains(id) {
        visited.insert(id.to_string());
        for instruction in map.get(id).unwrap(){
            match instruction {
                PointIs::At(_, _) => (),
                PointIs::From(_, _, a) => {visit(a, map, visited);},
                PointIs::Between(a, b) => {visit(a, map, visited); visit(b, map, visited);},
                PointIs::AlignTo(a, b) => {visit(a, map, visited); visit(b, map, visited);},
            }
        }
    }
}

fn part_2(string : &str) -> (i32,i32){
    let mut instructions =  HashMap::<String, HashSet<PointIs>>::new();

    let parsed = string.lines().map(|line| parse_line(line)).collect::<Vec<_>>();

    parsed.into_iter().for_each( |parse| {
        get_full_instructions(parse).into_iter().for_each(
            |(id, instruction)|{
                if !instructions.contains_key(&id){
                    instructions.insert(id.clone(), HashSet::<PointIs>::new());
                }
                instructions.get_mut(&id).unwrap().insert(instruction);
            }
        );
        }    
    );

    instructions = simplify(instructions);
    
    let mut visited = HashSet::<String>::new();
    visit("SHOVEL", &instructions, &mut visited);

    instructions.retain(|id, _| {
        !visited.contains(id)
    });

    for (__, is) in instructions.iter_mut() {
        is.retain(
            |i| {
                match i {
                    PointIs::At(_, _) => true,
                    PointIs::From(_, _, a) => !visited.contains(a),
                    PointIs::Between(a, b) => !visited.contains(a) && !visited.contains(b),
                    PointIs::AlignTo(a, b) => !visited.contains(a) && !visited.contains(b),
                }
            }
        );
    }

    add_magic_instruction(&mut instructions);

    let found = find_accessible_nodes(&instructions);
    *found.get("X").expect("Not found")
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