use std::collections::HashSet;
use std::env;
use std::fs;

fn get_file() -> String {
    let exe_path = env::current_exe().expect("Failed to get exe path");
    let filename = exe_path.parent().unwrap().join("input.txt");
    fs::read_to_string(filename).expect("File is missing")
}

enum Button {
    Append(u8),
    Mulitply(u8),
    Divide(u8),
    Replace(u8, u8),
    Oct,
    Bksp
}

fn parse_buttons(string : &str) -> Vec<Button>{
    string.replace('[', "").replace(']', "").split(' ').map(|string: &str|{
        let mut it = string.chars();
        match it.next().unwrap() {
            '/' => Button::Divide(it.next().unwrap().to_digit(10).unwrap() as u8),
            '*' => Button::Mulitply(it.next().unwrap().to_digit(10).unwrap() as u8),
            'b' => Button::Bksp,
            'o' => Button::Oct,

            val => {
                let a = val.to_digit(10).unwrap() as u8;
                match it.next() {
                    Some(_) => Button::Replace(a, it.skip(1).next().unwrap().to_digit(10).unwrap() as u8),
                    None => Button::Append(a)
                }
            },
        }
    }).collect()
}

fn get_possibilities_3(buttons : Vec<Button>) -> HashSet<u32>{
    let mut res = HashSet::from([0]);
    
    for button in buttons.iter(){
        let number = apply_button(0, button);
        res.insert(number);
        for button in buttons.iter(){
            let number = apply_button(number, button);
            res.insert(number);
            for button in buttons.iter(){
                let number = apply_button(number, button);
                res.insert(number);
            }
        }
    }
    res
}

fn get_possibilities(buttons : Vec<Button>) -> HashSet<u32>{
    let mut res = HashSet::from([0u32]);
    let mut new_res = vec![0u32];

    while !new_res.is_empty() {
        let number = new_res.pop().unwrap();
        for button in buttons.iter(){
            let number = apply_button(number, button);
            if number < 10000 && res.insert(number){
                new_res.push(number);
            }
        }
    }

    res
}

fn part_1(string : &str) -> u32 {
    get_possibilities_3(parse_buttons(string)).iter().sum()
}

fn part_2(string : &str) -> u32 {
    get_possibilities(parse_buttons(string)).iter().sum()
}

fn apply_button(number : u32, button : &Button) -> u32 {
    match button {
        Button::Append(a) => add_a(number, *a),
        Button::Mulitply(a) => multiply_a(number, *a),
        Button::Divide(a) => divide_a(number, *a),
        Button::Replace(a, b) => replace_a_b(number, *a, *b),
        Button::Oct => to_octal(number),
        Button::Bksp => bksp(number),
    }
}

fn to_octal(number : u32)-> u32 {
    let mut remainder = number;
    let mut return_number = 0u32;
    let mut divider = 1u32 << 30;
    for _ in 0..11 {
        return_number = return_number * 10 + remainder / divider;
        remainder = remainder % divider;

        divider >>= 3;
    }
    return_number
}

fn bksp(number : u32) -> u32 {
    number / 10
}

fn add_a(number : u32, a : u8) -> u32 {
    number*10 + a as u32
}

fn multiply_a(number : u32, a : u8) -> u32 {
    number * a as u32
}

fn divide_a(number : u32, a : u8) -> u32 {
    number / a as u32
}

fn replace_a_b(number : u32, a : u8, b : u8) -> u32 {
    let max_power = if number == 0 {0} else {number.ilog10()};

    let mut remainder = number;
    let mut return_number = 0u32;
    let mut divider = 10u32.pow(max_power);
    
    for _ in 0..=max_power {
        let c = (remainder / divider) as u8;
        return_number = return_number * 10 + (if c == a { b} else {c}) as u32;
        remainder %= divider;
        divider /= 10;
    }
    return_number
}

fn main() {
    println!("Part 1 : {}", part_1(&get_file()));
    println!("Part 2 : {}", part_2(&get_file()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_range() {
        assert_eq!(2, 2);
    }

    #[test]
    fn test_octal() {
        assert_eq!(to_octal(123), 173);
        assert_eq!(to_octal(173), 255);
        assert_eq!(to_octal(8), 10);
    }

    #[test]
    fn test_add() {
        assert_eq!(add_a(0, 3), 3);
        assert_eq!(add_a(3, 3), 33);
    }

    #[test]
    fn test_bksp() {
        assert_eq!(bksp(26), 2);
        assert_eq!(bksp(2), 0);
        assert_eq!(bksp(0), 0);
    }

    #[test]
    fn test_replace() {
        assert_eq!(replace_a_b(101, 1, 8), 808);
        assert_eq!(replace_a_b(0, 0, 8), 8);
        assert_eq!(replace_a_b(123456, 0, 8), 123456);
    }

    #[test]
    fn test_part_1(){
        assert_eq!(part_1("[9] [*9] [/2] [1->9] [oct] [bksp]"), 4268);
    }

    #[test]
    fn test_part_2(){
        assert_eq!(part_2("[9] [*9] [/2] [1->9] [oct] [bksp]"), 35332647);
    }

}