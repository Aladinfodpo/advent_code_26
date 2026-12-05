use std::env;
use std::fs;

fn get_file() -> String {
    let exe_path = env::current_exe().expect("Failed to get exe path");
    let filename = exe_path.parent().unwrap().join("input.txt");
    fs::read_to_string(filename).expect("File is missing")
}

fn main() {
    println!("Checking file...");
    println!("Part 1 = {}", count_tree_corner(text_to_mat(&get_file())));
}

fn text_to_mat(text :&str) -> Vec<Vec<bool>>{
    text.lines().map(|s| {
        s.chars().map(|c| match c {
            '#' => true,
            _ => false,
        }).collect::<Vec<_>>()
    }).collect::<Vec<_>>()
}

fn count_tree_rectangles(mat : Vec<Vec<bool>>) -> u32{
    let mut count = 0u32;
    let mut waiting_3c = Vec::<(usize, usize)>::new(); // remember x1, x2 coord
    
    for tree_line in mat.iter(){
        let mut waiting_2c = Vec::<usize>::new(); // remember x coord
        let mut current_waiting_3c = Vec::<(usize, usize)>::new(); // remember x2, x1 coord
        for (j, is_tree) in tree_line.iter().enumerate(){
            if *is_tree {
                for i1 in waiting_2c.iter() {
                    current_waiting_3c.push((*i1, j));
                }

                waiting_2c.push(j);
            }
        }
        
        for coord in current_waiting_3c.iter() {
            if waiting_3c.contains(&coord) {
                count += 1;
            }
        }

        waiting_3c.append(&mut current_waiting_3c);
    }
    count
}

fn count_tree_corner(mat : Vec<Vec<bool>>) -> u32{
    let mut count = 0u32;
    let mut waiting_3c = vec![Vec::<(usize, usize)>::new(); mat.len()]; // remember x1, x2 coord
    
    for (i, tree_line) in mat.iter().enumerate(){
        let mut waiting_2c = Vec::<usize>::new(); // remember x coord
        let mut current_waiting_3c = Vec::<(usize, usize)>::new(); // remember x2, x1 coord
        for (j, is_tree) in tree_line.iter().enumerate(){
            if *is_tree {
                for i1 in waiting_2c.iter() {
                    current_waiting_3c.push((*i1, j));
                }
                waiting_2c.push(j);
            }
        }
        
        for coord in current_waiting_3c.iter() {
            if waiting_3c[i].contains(&coord) {
                count += 1;
            }
        }

        for new_pair in current_waiting_3c{
            let expected_index = i + new_pair.1 - new_pair.0;
            if expected_index < mat.len() {
                waiting_3c[expected_index].push(new_pair);
            }
        }
        
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        assert_eq!(count_tree_corner(text_to_mat(concat!(
           "#...#\n",
           ".....\n",
           ".....\n",
           ".....\n",
           "#...#"
        ))), 1);
        assert_eq!(count_tree_corner(text_to_mat(concat!(
           ".#..#\n",
           ".....\n",
           ".....\n",
           ".#..#\n",
           "....."
        ))), 1);
        assert_eq!(count_tree_corner(text_to_mat(concat!(
           ".....\n",
           ".....\n",
           ".##..\n",
           ".##..\n",
           "....."
        ))), 1);
        assert_eq!(count_tree_corner(text_to_mat(concat!(
           "#.###\n",
           ".##.#\n",
           "##.##\n",
           ".#.#.\n",
           ".##.#"
        ))), 1);
        assert_eq!(count_tree_corner(text_to_mat(concat!(
           "#..#\n",
           ".##.\n",
           ".##.\n",
           "#..#\n"
        ))), 2);
        assert_eq!(count_tree_corner(text_to_mat(concat!(
           "#...#\n",
           ".....\n",
           "..#.#\n",
           ".....\n",
           "#.#.#"
        ))), 2);
        assert_eq!(count_tree_corner(text_to_mat(concat!(
           "#...#..\n",
           ".......\n",
           "..#...#\n",
           ".......\n",
           "#...#..\n",
           ".......\n",
           "..#...#"
        ))), 2);
        assert_eq!(count_tree_corner(text_to_mat(concat!(
           ".##..\n",
           ".##.#\n",
           ".....\n",
           "#.##.\n",
           "..##."
        ))), 2);
        assert_eq!(count_tree_corner(text_to_mat(concat!(
           "#.#.#\n",
           ".....\n",
           "#.#.#\n",
           ".....\n",
           "#.#.#"
        ))), 5);
        assert_eq!(count_tree_corner(text_to_mat(concat!(
           "#####\n",
           "#####\n",
           "#####\n",
           "#####\n",
           "#####"
        ))), 30);
    }
}