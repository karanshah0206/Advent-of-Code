use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    let reader = BufReader::new(File::open("input.txt")?);

    let grid: Vec<Vec<char>> = reader
        .lines()
        .map(|line| line.unwrap().chars().collect())
        .collect();

    let rows_length = grid.len();
    let cols_length = grid[0].len();

    let mut is_mul = false;
    let mut acc = 0u64;
    let mut result = 0u64;

    for col_idx in 0..cols_length {
        let op_char = grid[rows_length - 1][col_idx];

        if op_char == '*' {
            result += acc;
            acc = 1;
            is_mul = true;
        } else if op_char == '+' {
            result += acc;
            acc = 0;
            is_mul = false;
        }

        let mut current_num = 0u64;
        let mut has_number = false;

        for row_idx in 0..(rows_length - 1) {
            let char_at_pos = grid[row_idx][col_idx];

            if char_at_pos != ' ' {
                has_number = true;
                current_num *= 10;
                current_num += char_at_pos.to_digit(10).unwrap() as u64;
            }
        }

        if has_number {
            if is_mul { acc *= current_num } else { acc += current_num }
        }
    }
    result += acc;

    println!("{}", result);

    Ok(())
}
