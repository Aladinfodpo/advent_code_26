use std::collections::HashMap;
use std::env;
use std::fs;

fn get_file() -> String {
    let exe_path = env::current_exe().expect("Failed to get exe path");
    let filename = exe_path.parent().unwrap().join("input.txt");
    fs::read_to_string(filename).expect("File is missing")
}

fn main() {
    let numbers : Vec<u16> = get_file().lines().map(|line| line.parse::<u16>().expect("Line does not have a number")).collect();
    let res = process_numbers(numbers);
    println!("Part 1 = {}", mutliply_tuple(res.0));
    println!("Part 2 = {}", mutliply_tuple(res.1));
}

fn process_numbers(numbers : Vec<u16>) -> ([u16; 3], [u16; 3]){
    let mut seen = HashMap::<u16, u32>::new();
    for number in numbers{
        seen.entry(number).and_modify(|v| *v+=1).or_insert(1);
    }

    let mut sorted_occurences = seen.drain().collect::<Vec<(u16, u32)>>();
    sorted_occurences.sort_by(|a, b| b.1.cmp(&a.1));

    (sorted_occurences.iter().take(3).map(|a| a.0).collect::<Vec<_>>().try_into().expect("Not enough elements"),
    sorted_occurences.iter().rev().take(3).map(|a| a.0).collect::<Vec<_>>().try_into().expect("Not enough elements"))
}

fn mutliply_tuple(tab : [u16; 3]) -> u32{
    tab.iter().fold(1u32, |acc, x| acc * *x as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_part_1() {
        let res = process_numbers(vec![57,57,55,57,76,78,57,45,43,78,43,76,43,78,57,45,57,76,43,43,76]);
        assert_eq!(mutliply_tuple(res.0), 186276);
    }

    #[test]
    fn test_example_part_2() {
        let res = process_numbers(vec![57,57,55,57,76,78,57,45,43,78,43,76,43,78,57,45,57,76,43,43,76]);
        assert_eq!(mutliply_tuple(res.1), 193050);
    }
}