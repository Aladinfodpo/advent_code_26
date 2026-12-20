use std::env;
use std::fs;

fn get_file() -> String {
    let exe_path = env::current_exe().expect("Failed to get exe path");
    let filename = exe_path.parent().unwrap().join("input.txt");
    fs::read_to_string(filename).expect("File is missing")
}

#[derive(Debug)]
struct Password{
    seed : Vec<char>,
    start : usize,
    len : usize,
}

impl Password{
    fn read_from_string(string : &str) -> Self{
        let lines = string.lines().collect::<Vec<_>>();
        Password{
            seed: lines[0].split(' ').skip(1).next().unwrap().to_string().chars().collect(),
            start: lines[1].split(' ').skip(2).next().unwrap().parse().unwrap(),
            len: lines[2].split(' ').skip(2).next().unwrap().parse().unwrap(),
        }
    }
}

fn part_1(string : &str) -> String{
    let parameters = Password::read_from_string(string);
    let mut password = parameters.seed;

    let mut step = 1usize;
    while password.len() < parameters.len + parameters.start{
        let new_sequence : Vec<_> = password.iter().skip(step-1).take(step).rev().copied().collect();
        password.extend(new_sequence);
        step = step +1;
    }
    password.iter().skip(parameters.start-1).take(parameters.len).collect()
}

fn ceil_isqrt(x: usize) -> usize {
    if x == 0 {
        0
    } else {
        (x - 1).isqrt() + 1
    }
}

fn recurse_solve(parameters : &Password, index : usize) -> char{
    if index < parameters.seed.len(){
        parameters.seed[index]
    }else {
        let step = ceil_isqrt(8*(index + 1 - parameters.seed.len()) + 1)/2;  
        let l = parameters.seed.len() + step*(step+1)/2;
        recurse_solve(parameters, step - 1 + (l-1-index))
    }
}

fn part_2(string : &str, add_trillion : bool) -> String{
    let mut parameters = Password::read_from_string(string);
    if add_trillion {
        parameters.start += 100000000000000; 
    }
    (0..parameters.len).map(|i| recurse_solve(&parameters, parameters.start -1 + i)).collect()
}

fn main() {
    println!("Part 1: {:?}", part_1(&get_file()));
    println!("Part 2: {:?}", part_2(&get_file(), true));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        assert_eq!(part_1(concat!(
            "Seed: abcde\n",
            "Password start: 60\n",
            "Password length: 8\n"
        )), "dceacbed".to_string());
    }

    #[test]
    fn test_1_2() {
        assert_eq!(part_2(concat!(
            "Seed: abcde\n",
            "Password start: 60\n",
            "Password length: 8\n"
        ), false), "dceacbed".to_string());
    }

    #[test]
    fn test_2() {
        assert_eq!(part_2(concat!(
            "Seed: abcde\n",
            "Password start: 60\n",
            "Password length: 8\n"
        ), true), "edebcaac".to_string());
    }
}