use std::env;
use std::fs;

fn get_file() -> String {
    let exe_path = env::current_exe().expect("Failed to get exe path");
    let filename = exe_path.parent().unwrap().join("input.txt");
    fs::read_to_string(filename).expect("File is missing")
}

fn parse_color(c : char) -> u8{
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Not a color")
    }
}

fn string_to_instruction(s : &str) -> Vec<u8>{
    s.chars().map(parse_color).collect()
}

fn apply_program(program : Vec<u8>) -> u32{
    let mut current = 0u8;
    let mut distance = 0u32;
    for instruction in program{
        distance += (instruction + (if current >= instruction {6} else {0}) - current) as u32;
        current = instruction;
    }
    distance
}

fn apply_best_program(program : Vec<u8>) -> u32{
    let mut count = [0u32; 6];

    for instruction in program{
        count[instruction as usize] += 1;
    }

    count.rotate_left(1);

    let mut distance = 0u32;
    let mut last = 0u8;
    for (i, c) in count.iter().rev().enumerate(){
        distance += c.saturating_sub(1) * 6;

        if *c > 0 {
           distance += 6 + last as u32 - (i as u32);
           last = i as u8;
        }         
    }

    distance
}

fn main() {
    println!("Part 1 = {}", apply_program(string_to_instruction(&get_file())));
    println!("Part 2 = {}", apply_best_program(string_to_instruction(&get_file())));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_range() {
        assert_eq!(apply_program(string_to_instruction("obbvb")), 16);
        assert_eq!(apply_program(string_to_instruction("roygbv")), 11);
        assert_eq!(apply_program(string_to_instruction("vbgyor")), 30);
        assert_eq!(apply_program(string_to_instruction("vvvvvv")), 35);
    }

    #[test]
    fn test_best_range() {
        assert_eq!(apply_best_program(string_to_instruction("rybryb")), 32);
        assert_eq!(apply_best_program(string_to_instruction("vrvbvg")), 33);
        assert_eq!(apply_best_program(string_to_instruction("groovyyoyo")), 55);
        assert_eq!(apply_best_program(string_to_instruction("roygbvroygbvroygbv")), 103);
    }
}