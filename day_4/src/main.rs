use std::env;
use std::fs;

fn get_file() -> String {
    let exe_path = env::current_exe().expect("Failed to get exe path");
    let filename = exe_path.parent().unwrap().join("input.txt");
    fs::read_to_string(filename).expect("File is missing")
}

fn main() {
    println!("Part 1 : {}",parse_text(&get_file()));
    println!("Part 2 : {}",parse_text_p2(&get_file()));
}

fn color_to_int(c : char) -> u8 {
    match c {
        '?' => 0,
        'r' => 1,
        'o' => 2,
        'y' => 3,
        'g' => 4,
        'b' => 5,
        'v' => 6,
        _ => panic!("Not a color")
    }
}

fn string_to_code(string : &str) -> Vec<u8>{
    string.chars().map(color_to_int).collect()
}

fn count_colors_required(code : Vec<u8>)-> u32{
    for size_instruction in 1..code.len(){
        let mut current_seq = vec![0u8; size_instruction];

        let mut it = code.iter().enumerate();
        loop {
         match it.next() {
            Some((i, color)) => {
                let i_cur = i.rem_euclid(size_instruction);
                if *color != 0 && current_seq[i_cur] != 0 && *color != current_seq[i_cur]{
                    break;
                }
                if *color != 0 {current_seq[i_cur] = *color;}
            },
            None => return size_instruction as u32,
            }
        };
    }
    code.len() as u32
}

fn parse_text(string : &str) -> u32{
    string.lines().fold(0u32, |acc, x| acc + count_colors_required(string_to_code(x)))
}

fn parse_text_p2(string : &str) -> u32{
    count_colors_required(string_to_code(&string.replace("\r\n", "")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        assert_eq!(parse_text("rgbrgbrgbr"), 3);
        assert_eq!(parse_text("?rv"), 2);
        assert_eq!(parse_text("o??v???y"), 5);
        assert_eq!(parse_text(concat!(
            "rgbrgbrgbr\n",
            "?rv\n",
            "o??v???y\n",
            "??bg?v??\n",
            "??b?????\n",
            "???",
        )), 16);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(parse_text_p2(concat!(
            "rro??\n",
            "?g\n",
            "?g???\n",
            "??r?????\n",
            "??g?\n",
            "??\n",
            "yy?v?o\n",
            "???v\n",
            "b?g??\n",
            "?y??v?or\n",
            "????r?o\n",
            "??\n",
            "?????\n",
            "?r??v?r",
        )), 16);
    }
}